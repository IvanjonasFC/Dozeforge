/**
 * Generic TTL-aware cache store for ADB-bound data.
 *
 * Each entry is keyed by an arbitrary string (e.g. "privacy:38121FDJG00H7T")
 * and holds a typed value, the time it was fetched, and its TTL. Calling
 * `getOrFetch` returns the cached value if still fresh, otherwise runs the
 * fetcher and stores the result.
 *
 * The store is reactive — Svelte 5 components subscribed to `lastFetched(key)`
 * via $derived will re-render when the timestamp moves.
 *
 * Cross-tab navigation no longer triggers full reloads: the second time a
 * user opens a page within the TTL window, data renders instantly.
 */

import { adbGate } from './gate.svelte';

interface Entry<T> {
  value: T;
  fetchedAt: number;
  ttlMs: number;
}

/** A fetch currently in flight, plus a hook to promote it to foreground. */
interface InFlight {
  promise: Promise<unknown>;
  /**
   * Called when a foreground caller joins a background request: it skips the
   * gate's idle wait and re-accounts the fetch as high-priority. No-op once the
   * request is already promoted or has settled.
   */
  promote: () => void;
}

class CacheStore {
  // SvelteMap is reactive when used inside .svelte.ts — plain Map is not,
  // but for our purposes only `lastFetched` needs reactivity and we expose
  // a $state-tracked timestamp counter for that.
  private entries = new Map<string, Entry<unknown>>();
  private bumpCounter = $state(0);
  // In-flight fetches keyed by cache key. Guarantees single-flight: concurrent
  // callers for the same key (e.g. background warmup + a page navigation) share
  // one request instead of hammering ADB with duplicates.
  private inflight = new Map<string, InFlight>();

  /**
   * Returns cached value if fresh, otherwise fetches and stores.
   * Errors from the fetcher are propagated; the cache is NOT polluted with
   * partial/failed responses.
   *
   * Pass `{ background: true }` for prefetch/warmup calls: those YIELD the ADB
   * transport to any foreground (user-facing) fetch via the priority gate, so
   * background warming never makes the active view feel stuck. Foreground calls
   * (the default) register as high-priority for the duration of the fetch.
   */
  async getOrFetch<T>(
    key: string,
    ttlMs: number,
    fetcher: () => Promise<T>,
    opts?: { background?: boolean }
  ): Promise<T> {
    const entry = this.entries.get(key) as Entry<T> | undefined;
    const now = Date.now();
    if (entry && now - entry.fetchedAt < entry.ttlMs) {
      return entry.value;
    }
    // Coalesce concurrent misses for the same key into a single request.
    const existing = this.inflight.get(key);
    if (existing) {
      // A foreground caller joining a background request promotes it, so the
      // user's navigation never waits behind the gate's idle/quiet window.
      if (opts?.background !== true) existing.promote();
      return existing.promise as Promise<T>;
    }

    const background = opts?.background === true;
    // `promoted` = this request currently holds a foreground slot on the gate,
    // so begin()/end() stay balanced. Foreground requests start promoted.
    let promoted = !background;
    let settled = false;
    let signalPromote: (() => void) | null = null;
    const promoteSignal = new Promise<void>((resolve) => { signalPromote = resolve; });
    const promote = (): void => {
      if (promoted || settled) return;
      promoted = true;
      adbGate.begin();     // re-account this fetch as foreground priority
      signalPromote?.();   // stop waiting for the channel to be idle
    };

    const request = (async () => {
      // Priority gate: background warmup waits for the channel to be idle —
      // unless a foreground caller promotes it first. Foreground work claims a
      // slot immediately so the warmer steps aside for it.
      if (background) {
        await Promise.race([adbGate.whenIdle(), promoteSignal]);
      } else {
        adbGate.begin();
      }
      try {
        const value = await fetcher();
        this.entries.set(key, { value, fetchedAt: Date.now(), ttlMs });
        this.bumpCounter++;
        return value;
      } finally {
        settled = true;
        if (promoted) adbGate.end();
        // Whether it resolved or threw, the request is no longer in flight.
        this.inflight.delete(key);
      }
    })();
    this.inflight.set(key, { promise: request, promote });
    return request;
  }

  /**
   * Returns the cached value WITHOUT triggering a fetch.
   * Useful for derived data (e.g. health score computed from multiple sources).
   */
  peek<T>(key: string): T | null {
    const entry = this.entries.get(key) as Entry<T> | undefined;
    if (!entry) return null;
    return entry.value;
  }

  /** Returns the epoch ms at which `key` was last fetched, or null. */
  lastFetched(key: string): number | null {
    // Reading bumpCounter ties this fn into the reactive graph so consumers
    // re-evaluate when any cache write occurs.
    void this.bumpCounter;
    const entry = this.entries.get(key);
    return entry ? entry.fetchedAt : null;
  }

  /** Invalidates a single entry. Next read will trigger a fetch. */
  invalidate(key: string): void {
    if (this.entries.delete(key)) this.bumpCounter++;
  }

  /** Invalidates every entry matching a key prefix (e.g. "privacy:"). */
  invalidatePrefix(prefix: string): void {
    let removed = 0;
    for (const k of this.entries.keys()) {
      if (k.startsWith(prefix)) {
        this.entries.delete(k);
        removed++;
      }
    }
    if (removed > 0) this.bumpCounter++;
  }

  /** Flush everything — used on device disconnect. */
  invalidateAll(): void {
    if (this.entries.size > 0) {
      this.entries.clear();
      this.bumpCounter++;
    }
  }

  /** Debug helper: list all keys + ages. */
  inspect(): Array<{ key: string; ageMs: number; ttlMs: number }> {
    const now = Date.now();
    return Array.from(this.entries.entries()).map(([k, e]) => ({
      key: k,
      ageMs: now - e.fetchedAt,
      ttlMs: e.ttlMs
    }));
  }
}

export const cache = new CacheStore();

/**
 * TTL presets — exported so call sites use the same constants.
 * Adjust here if any module proves too aggressive or too stale.
 */
export const TTL = {
  /** Volatile data that should refresh quickly. Battery level, processes. */
  short: 30_000,            // 30s
  /** Slowly-changing data. Sleep stats, package lists. */
  medium: 5 * 60_000,       // 5 min
  /** Near-static data. DNS settings, system tweaks. */
  long: 15 * 60_000,        // 15 min
  /** APK inventory — only changes when apps are installed/removed. */
  inventory: 24 * 60 * 60_000  // 24 h
} as const;
