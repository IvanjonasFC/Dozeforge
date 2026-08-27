/**
 * Background cache warming — makes tab switches feel instant.
 *
 * After the current page has loaded, this trickles the other tabs' data into the
 * shared `cache` (the same keys the pages read), ONE request at a time with a
 * pause between each. That way:
 *   - ADB (a single transport) is never saturated, so the current view stays fluid.
 *   - By the time the user opens another tab, its data is already cached and the
 *     page renders instantly from `cache.peek` (no skeleton).
 *
 * Each task is a no-op if the entry is already fresh (TTL) or the user already
 * visited that tab, so nothing is fetched twice. Aborts cleanly if the selected
 * device changes mid-run.
 */

import { cache, TTL } from './cache.svelte';
import { api } from '$tauri/api';

let running = false;
let target = '';

/** Schedule a background warm for `serial`. Safe to call repeatedly. */
export function warmCache(serial: string): void {
  if (!serial) return;
  target = serial;
  if (running) return; // an in-flight run will pick up the new target
  running = true;
  // Let the current page's own fetch finish first, then trickle the rest in.
  setTimeout(() => void run(serial), 1200);
}

async function run(serial: string): Promise<void> {
  // Ordered lightest → heaviest, common tabs first. NOTE: the two heaviest
  // battery dumps — batteryHealth(force) and batteryPerApp, each a full
  // `dumpsys batterystats --charged` — are deliberately NOT warmed here. They
  // contended with the Sleep page's own (uncached) `--charged` fetch for kernel
  // wakelocks and with the 5s battery heartbeat, which could leave that section
  // empty. Both load on demand when their tab is opened instead.
  const tasks: Array<[string, number, () => Promise<unknown>]> = [
    ['overview:' + serial, TTL.short, () => api.overviewSnapshot(serial)],
    ['privacy:' + serial, TTL.medium, () => api.getPrivacyState(serial)],
    ['packages:' + serial, TTL.medium, () => api.listPackages(serial)],
    ['tweaks:' + serial, TTL.medium, () => api.getSystemTweaks(serial)],
    ['perf:' + serial, TTL.medium, () => api.getPerformanceSettings(serial)],
    ['props:' + serial, TTL.medium, () => api.getSystemProperties(serial)],
    ['storage:' + serial, TTL.medium, () => api.storageOverview(serial)],
    ['miscat:' + serial, TTL.medium, () => api.miscategorizedApps(serial)],
    ['bloat:' + serial, TTL.long, () => api.bloatwareRecommendations(serial)],
    ['dangerous_perms:' + serial, TTL.medium, () => api.getDangerousPermissions(serial)],
  ];

  try {
    for (const [key, ttl, fetcher] of tasks) {
      if (target !== serial) break; // device changed → abort this run
      try {
        // background:true → each task waits for the ADB channel to be idle
        // (via the priority gate) so it never competes with the user's own
        // fetches. The user's active view always wins the transport.
        await cache.getOrFetch(key, ttl, fetcher, { background: true });
      } catch {
        /* best-effort: the page will fetch/retry on its own if needed */
      }
      await pause(); // small extra spacing even when the channel is idle
    }
  } finally {
    running = false;
    // A device switch happened while running → warm the new one.
    if (target && target !== serial) warmCache(target);
  }
}

/**
 * Small gap between background requests. The priority gate already yields to
 * foreground work, so this only adds gentle spacing when the channel is idle.
 */
function pause(ms = 250): Promise<void> {
  return new Promise((r) => setTimeout(r, ms));
}
