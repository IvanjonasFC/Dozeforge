/**
 * ADB transport scheduling — the three pieces that keep the single ADB channel
 * fast and fluid. Import everything from `$stores/adb` so call sites don't
 * depend on the internal file layout:
 *
 *   - `cache` / `TTL` : TTL-aware cache with single-flight (dedupes concurrent
 *     fetches for the same key).
 *   - `adbGate`        : cooperative priority gate — user-facing fetches preempt
 *     background warmup on the single transport.
 *   - `warmCache`      : background warmer that trickles other tabs' data in,
 *     yielding the channel to foreground work via the gate.
 */

export { cache, TTL } from './cache.svelte';
export { adbGate } from './gate.svelte';
export { warmCache } from './prefetch.svelte';
