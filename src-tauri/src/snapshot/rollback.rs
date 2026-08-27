//! Snapshot rollback.
//!
//! Two modes, one code path:
//!  - [`RollbackMode::DryRun`] builds the exact restore plan (commands + the
//!    state each package/op would end up in) **without touching the device**.
//!  - [`RollbackMode::Apply`] executes the plan, then **re-reads live state**
//!    and diffs it against the snapshot so the caller knows the restore
//!    actually took, per item.
//!
//! Both modes refuse to run across an SDK change (bootloop risk) and warn on a
//! security-patch mismatch.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::adb::{AdbClient, DeviceSerial};
use crate::error::{Error, Result};
use crate::parsers::{AppOpMode, AppOpState, AppOpsParser, PackageName, Parser, StandbyBucket};

use super::store::StoredSnapshot;

/// Whether a rollback should simulate (preview) or actually apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RollbackMode {
    /// Build the plan; do not touch the device.
    DryRun,
    /// Execute the plan and verify the result.
    Apply,
}

/// One restore action the engine would take (or took).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedItem {
    /// Human target, e.g. `com.foo · RUN_IN_BACKGROUND` or `com.foo · standby`.
    pub target: String,
    /// The value this action restores the target to (display form).
    pub expected: String,
    /// The exact shell command that will be issued.
    pub command: String,
}

/// Post-apply verification for a single target.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifyItem {
    pub target: String,
    /// Value we intended to restore (display form).
    pub expected: String,
    /// Value read back from the device after applying, if we could read it.
    pub actual: Option<String>,
    /// `true` when the live value matches the snapshot.
    pub ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackReport {
    pub mode: RollbackMode,
    /// Flat list of raw commands (kept for a raw/expandable view).
    pub commands: Vec<String>,
    /// Structured restore plan (always populated, both modes).
    pub plan: Vec<PlannedItem>,
    /// Commands that ran successfully (0 in dry-run).
    pub applied: u32,
    /// Commands that failed, with reason (empty in dry-run).
    pub failed: Vec<(String, String)>,
    /// Per-target verification (empty in dry-run).
    pub verified: Vec<VerifyItem>,
    pub verify_ok: u32,
    pub verify_mismatch: u32,
}

pub struct Rollback<'a> {
    pub client: &'a AdbClient,
    pub serial: &'a DeviceSerial,
}

impl<'a> Rollback<'a> {
    /// Build the restore plan from a snapshot. Pure; no device I/O.
    pub fn plan(snapshot: &StoredSnapshot, only: Option<&[PackageName]>) -> Vec<PlannedItem> {
        let mut items = Vec::new();
        let allowed = only.map(|s| s.iter().collect::<std::collections::HashSet<_>>());
        let pkg_allowed =
            |p: &PackageName| -> bool { allowed.as_ref().map(|s| s.contains(p)).unwrap_or(true) };

        for (pkg, ops) in &snapshot.appops {
            if !pkg_allowed(pkg) {
                continue;
            }
            for AppOpState { op, mode, .. } in ops {
                let value = AppOpMode::as_cmd_value(*mode);
                items.push(PlannedItem {
                    target: format!("{pkg} · {op}"),
                    expected: value.to_string(),
                    command: format!("cmd appops set {pkg} {op} {value}"),
                });
            }
        }
        for (pkg, raw_bucket) in &snapshot.standby {
            if !pkg_allowed(pkg) {
                continue;
            }
            let bucket = StandbyBucket::from_raw(*raw_bucket).unwrap_or(StandbyBucket::Active);
            let n = bucket as u8;
            items.push(PlannedItem {
                target: format!("{pkg} · standby"),
                expected: format!("{bucket:?} ({n})"),
                command: format!("am set-standby-bucket {pkg} {n}"),
            });
        }
        items
    }

    /// Run a rollback in the requested [`RollbackMode`].
    pub async fn run(
        &self,
        snapshot: &StoredSnapshot,
        only: Option<&[PackageName]>,
        mode: RollbackMode,
    ) -> Result<RollbackReport> {
        // Safety gate runs in BOTH modes: previewing a plan you cannot legally
        // apply is misleading, so we surface the incompatibility up front.
        let live = self.client.build_identity(self.serial).await?;
        if !snapshot.identity.is_compatible_with(&live) {
            return Err(Error::SnapshotIncompatible {
                snapshot_sdk: snapshot.identity.sdk_int,
                device_sdk: live.sdk_int,
            });
        }
        if snapshot.identity.security_patch_month != live.security_patch_month
            || snapshot.identity.security_patch_year != live.security_patch_year
        {
            warn!(
                target: "dozeforge::rollback",
                snapshot_patch = %format!("{}-{:02}", snapshot.identity.security_patch_year, snapshot.identity.security_patch_month),
                device_patch = %format!("{}-{:02}", live.security_patch_year, live.security_patch_month),
                "patch level differs from snapshot -- continuing"
            );
        }

        let plan = Self::plan(snapshot, only);
        let commands: Vec<String> = plan.iter().map(|p| p.command.clone()).collect();

        // Dry-run stops here: the plan is the deliverable.
        if mode == RollbackMode::DryRun {
            return Ok(RollbackReport {
                mode,
                commands,
                plan,
                applied: 0,
                failed: Vec::new(),
                verified: Vec::new(),
                verify_ok: 0,
                verify_mismatch: 0,
            });
        }

        // Apply: execute each command best-effort.
        let mut applied = 0u32;
        let mut failed = Vec::new();
        for cmd in &commands {
            match self
                .client
                .invoker
                .shell(self.serial, cmd, Duration::from_secs(8))
                .await
            {
                Ok(_) => applied += 1,
                Err(e) => failed.push((cmd.clone(), e.to_string())),
            }
        }

        // Re-verify: read live state back and diff against the snapshot.
        let verified = self.verify(snapshot, only).await;
        let verify_ok = verified.iter().filter(|v| v.ok).count() as u32;
        let verify_mismatch = verified.len() as u32 - verify_ok;

        Ok(RollbackReport {
            mode,
            commands,
            plan,
            applied,
            failed,
            verified,
            verify_ok,
            verify_mismatch,
        })
    }

    /// Re-read live appops + standby buckets and compare to the snapshot.
    /// Best-effort: unreadable targets are reported as mismatches (except an
    /// absent op whose snapshot value is `default`, which is a real match).
    async fn verify(
        &self,
        snapshot: &StoredSnapshot,
        only: Option<&[PackageName]>,
    ) -> Vec<VerifyItem> {
        let allowed = only.map(|s| s.iter().collect::<std::collections::HashSet<_>>());
        let pkg_allowed =
            |p: &PackageName| -> bool { allowed.as_ref().map(|s| s.contains(p)).unwrap_or(true) };

        let mut out = Vec::new();

        for (pkg, ops) in &snapshot.appops {
            if !pkg_allowed(pkg) {
                continue;
            }
            // Read the live appops for this package once.
            let live_ops: Vec<AppOpState> = match self
                .client
                .invoker
                .shell(
                    self.serial,
                    &format!("cmd appops get {pkg}"),
                    Duration::from_secs(8),
                )
                .await
            {
                Ok(raw) => AppOpsParser {
                    package: pkg.clone(),
                }
                .parse(&raw)
                .unwrap_or_default(),
                Err(_) => Vec::new(),
            };
            for AppOpState { op, mode, .. } in ops {
                let live = live_ops.iter().find(|o| &o.op == op).map(|o| o.mode);
                let ok = match live {
                    Some(m) => m == *mode,
                    // An op absent from `appops get` is at its default.
                    None => *mode == AppOpMode::Default,
                };
                out.push(VerifyItem {
                    target: format!("{pkg} · {op}"),
                    expected: AppOpMode::as_cmd_value(*mode).to_string(),
                    actual: live.map(|m| AppOpMode::as_cmd_value(m).to_string()),
                    ok,
                });
            }
        }

        for (pkg, raw_bucket) in &snapshot.standby {
            if !pkg_allowed(pkg) {
                continue;
            }
            let expected_bucket =
                StandbyBucket::from_raw(*raw_bucket).unwrap_or(StandbyBucket::Active);
            let expected_n = expected_bucket as u8 as i32;
            let live_n: Option<i32> = match self
                .client
                .invoker
                .shell(
                    self.serial,
                    &format!("am get-standby-bucket {pkg}"),
                    Duration::from_secs(5),
                )
                .await
            {
                Ok(raw) => raw.trim().parse::<i32>().ok(),
                Err(_) => None,
            };
            let ok = live_n == Some(expected_n);
            out.push(VerifyItem {
                target: format!("{pkg} · standby"),
                expected: format!("{expected_bucket:?} ({expected_n})"),
                actual: live_n.map(|n| match StandbyBucket::from_raw(n) {
                    Some(b) => format!("{b:?} ({n})"),
                    None => n.to_string(),
                }),
                ok,
            });
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adb::BuildIdentity;
    use crate::parsers::AppOpMode;
    use crate::snapshot::store::StoredSnapshot;

    fn fixture() -> StoredSnapshot {
        let identity = BuildIdentity {
            sdk_int: 34,
            security_patch_year: 2026,
            security_patch_month: 3,
            fingerprint: "fp".into(),
        };
        let appops = vec![
            (
                PackageName("com.foo".into()),
                vec![
                    AppOpState {
                        package: PackageName("com.foo".into()),
                        op: "RUN_IN_BACKGROUND".into(),
                        mode: AppOpMode::Allow,
                    },
                    AppOpState {
                        package: PackageName("com.foo".into()),
                        op: "WAKE_LOCK".into(),
                        mode: AppOpMode::Ignore,
                    },
                ],
            ),
            (
                PackageName("com.bar".into()),
                vec![AppOpState {
                    package: PackageName("com.bar".into()),
                    op: "RUN_ANY_IN_BACKGROUND".into(),
                    mode: AppOpMode::Default,
                }],
            ),
        ];
        let standby = vec![
            (PackageName("com.foo".into()), 40), // Rare
            (PackageName("com.bar".into()), 10), // Active
        ];
        StoredSnapshot::new(DeviceSerial("serial".into()), identity, appops, standby)
    }

    #[test]
    fn plan_restores_appops_and_standby() {
        let snap = fixture();
        let plan = Rollback::plan(&snap, None);
        let cmds: Vec<&str> = plan.iter().map(|p| p.command.as_str()).collect();
        assert!(cmds.contains(&"cmd appops set com.foo RUN_IN_BACKGROUND allow"));
        assert!(cmds.contains(&"cmd appops set com.foo WAKE_LOCK ignore"));
        assert!(cmds.contains(&"cmd appops set com.bar RUN_ANY_IN_BACKGROUND default"));
        assert!(cmds.contains(&"am set-standby-bucket com.foo 40"));
        assert!(cmds.contains(&"am set-standby-bucket com.bar 10"));
        assert_eq!(plan.len(), 5);
    }

    #[test]
    fn plan_respects_only_filter() {
        let snap = fixture();
        let only = vec![PackageName("com.foo".into())];
        let plan = Rollback::plan(&snap, Some(&only));
        assert!(plan.iter().all(|p| p.target.starts_with("com.foo")));
        assert_eq!(plan.len(), 3); // 2 appops + 1 standby
    }

    #[test]
    fn plan_standby_uses_raw_bucket_value() {
        let snap = fixture();
        let plan = Rollback::plan(&snap, None);
        let foo_standby = plan
            .iter()
            .find(|p| p.target == "com.foo · standby")
            .unwrap();
        assert_eq!(foo_standby.command, "am set-standby-bucket com.foo 40");
        assert_eq!(foo_standby.expected, "Rare (40)");
    }
}
