//! Parses `dumpsys package <pkg>` to list an app's **broadcast receivers** and
//! **services** (the components that actually wake the device / run in the
//! background) together with the intent actions they listen for and whether the
//! component is currently disabled.
//!
//! This powers the surgical "disable a single wakeup receiver instead of the
//! whole app" feature: e.g. kill a `BOOT_COMPLETED` receiver or a push
//! `MESSAGING_EVENT` service while leaving the rest of the app working.
//!
//! Components without intent filters never appear in the resolver tables, which
//! is fine — those are exactly the ones that can't self-start in the background.

use std::collections::HashMap;
use std::collections::HashSet;

use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ComponentKind {
    Receiver,
    Service,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppComponent {
    /// Full `com.pkg/.Class` component name, as passed to `pm enable|disable`.
    pub component: String,
    /// Class part only (after the `/`), for compact display.
    pub short: String,
    pub kind: ComponentKind,
    /// Intent actions this component listens for (e.g. `BOOT_COMPLETED`).
    pub actions: Vec<String>,
    /// `false` when the component is in the package's `disabledComponents:` set.
    pub enabled: bool,
}

// A `<owner>/<class>` component token, e.g. `com.pkg/.BootReceiver`.
static COMPONENT: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"([a-zA-Z0-9_.]+)/([a-zA-Z0-9_.$]+)").unwrap());

pub struct AppComponentsParser;

impl AppComponentsParser {
    /// Parse the receivers + services declared by `pkg` from its
    /// `dumpsys package <pkg>` dump.
    pub fn parse(pkg: &str, dump: &str) -> Vec<AppComponent> {
        let disabled = parse_disabled(dump);

        let mut order: Vec<String> = Vec::new();
        let mut map: HashMap<String, (ComponentKind, Vec<String>)> = HashMap::new();

        let mut section: Option<ComponentKind> = None;
        let mut current_action: Option<String> = None;

        for line in dump.lines() {
            let trimmed = line.trim();

            // Section boundaries: "<X> Resolver Table:". We only care about
            // receivers and services; the Activity/Provider tables are ignored.
            if trimmed.ends_with("Resolver Table:") {
                section = if trimmed.starts_with("Receiver") {
                    Some(ComponentKind::Receiver)
                } else if trimmed.starts_with("Service") {
                    Some(ComponentKind::Service)
                } else {
                    None
                };
                current_action = None;
                continue;
            }
            // A blank line or a top-level "Packages:" ends the resolver tables.
            if !line.starts_with(' ') && !trimmed.is_empty() {
                section = None;
            }
            let Some(kind) = section else { continue };

            // An action header is an indented, single-token line ending in ':'
            // that looks like a dotted intent action (no space, no '/').
            let token = trimmed.trim_end_matches(':');
            if trimmed.ends_with(':')
                && !trimmed.contains(' ')
                && !trimmed.contains('/')
                && token.contains('.')
            {
                current_action = Some(token.to_string());
                continue;
            }

            // A component line: `<hex> com.pkg/.Class filter <hex>`.
            if let Some(caps) = COMPONENT.captures(line) {
                if &caps[1] != pkg {
                    continue;
                }
                let full = format!("{}/{}", &caps[1], &caps[2]);
                let entry = map.entry(full.clone()).or_insert_with(|| {
                    order.push(full.clone());
                    (kind, Vec::new())
                });
                if let Some(action) = &current_action {
                    if !entry.1.contains(action) {
                        entry.1.push(action.clone());
                    }
                }
            }
        }

        order
            .into_iter()
            .filter_map(|full| {
                let (kind, actions) = map.remove(&full)?;
                let short = full
                    .split_once('/')
                    .map_or_else(|| full.clone(), |(_, c)| c.to_string());
                let enabled = !disabled.contains(&full);
                Some(AppComponent {
                    component: full,
                    short,
                    kind,
                    actions,
                    enabled,
                })
            })
            .collect()
    }
}

/// Collects the full component names listed under `disabledComponents:`.
fn parse_disabled(dump: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut in_block = false;
    for line in dump.lines() {
        let trimmed = line.trim();
        if trimmed == "disabledComponents:" {
            in_block = true;
            continue;
        }
        if in_block {
            if !trimmed.is_empty() && !trimmed.contains(' ') && trimmed.contains('/') {
                out.insert(trimmed.to_string());
            } else {
                in_block = false;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
Receiver Resolver Table:
  Non-Data Actions:
      android.intent.action.BOOT_COMPLETED:
        3f2a com.example.app/.BootReceiver filter a1b2
      android.net.conn.CONNECTIVITY_CHANGE:
        4c5d com.example.app/.NetReceiver filter c3d4
Service Resolver Table:
  Non-Data Actions:
      com.google.firebase.MESSAGING_EVENT:
        7e8f com.example.app/.FcmService filter e5f6
Activity Resolver Table:
  Non-Data Actions:
      android.intent.action.MAIN:
        9a0b com.example.app/.MainActivity filter 1122
Packages:
  Package [com.example.app] (abc123):
    userId=10234
    disabledComponents:
      com.example.app/.NetReceiver
    enabledComponents:
";

    #[test]
    fn lists_receivers_and_services_only() {
        let out = AppComponentsParser::parse("com.example.app", SAMPLE);
        // BootReceiver + NetReceiver + FcmService — the MainActivity is excluded.
        assert_eq!(out.len(), 3);
        assert!(out
            .iter()
            .all(|c| c.component.starts_with("com.example.app/")));
        assert!(!out.iter().any(|c| c.short == ".MainActivity"));
    }

    #[test]
    fn captures_kind_actions_and_disabled_state() {
        let out = AppComponentsParser::parse("com.example.app", SAMPLE);

        let boot = out.iter().find(|c| c.short == ".BootReceiver").unwrap();
        assert_eq!(boot.kind, ComponentKind::Receiver);
        assert!(boot
            .actions
            .contains(&"android.intent.action.BOOT_COMPLETED".to_string()));
        assert!(boot.enabled);

        let net = out.iter().find(|c| c.short == ".NetReceiver").unwrap();
        assert!(!net.enabled); // listed under disabledComponents

        let fcm = out.iter().find(|c| c.short == ".FcmService").unwrap();
        assert_eq!(fcm.kind, ComponentKind::Service);
        assert!(fcm.enabled);
    }

    #[test]
    fn foreign_owner_components_are_ignored() {
        let dump = "\
Receiver Resolver Table:
      android.intent.action.BOOT_COMPLETED:
        3f2a com.other.app/.TheirReceiver filter a1b2
";
        let out = AppComponentsParser::parse("com.example.app", dump);
        assert!(out.is_empty());
    }
}
