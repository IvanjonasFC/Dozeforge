/**
 * Cooperative priority gate for the single ADB transport.
 *
 * ADB serializes commands on one transport (it assumes local-id 1 — parallel
 * commands intermix), so the only way to keep the UI feeling instant is to make
 * the *user's* work win the channel and background warmup step aside.
 *
 * Foreground (user-facing) fetches register via begin()/end(). Background warmup
 * awaits whenIdle() before each task, so it only fetches while the user isn't
 * actively pulling data. A short quiet period debounces bursts of navigation so
 * the warmup doesn't resume between two quick taps.
 *
 * This is cooperative, not preemptive: an ADB call already in flight can't be
 * cancelled, but the gate guarantees the *next* background task yields — which
 * is what removes the "stuck for a second" feeling when navigating.
 */

const delay = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));

class AdbGate {
  /** Count of foreground fetches currently in flight. */
  private foreground = 0;
  /** Epoch ms of the last foreground fetch completion. */
  private lastForegroundEnd = 0;

  /** Mark the start of a foreground (high-priority) fetch. */
  begin(): void {
    this.foreground++;
  }

  /** Mark the end of a foreground fetch. */
  end(): void {
    this.foreground = Math.max(0, this.foreground - 1);
    this.lastForegroundEnd = Date.now();
  }

  /** True while any user-facing fetch is in flight. */
  get isBusy(): boolean {
    return this.foreground > 0;
  }

  /**
   * Resolves once no foreground work is in flight AND a quiet period has passed
   * since the last one finished. Used by the background warmer to yield.
   */
  async whenIdle(quietMs = 300): Promise<void> {
    for (;;) {
      while (this.foreground > 0) await delay(80);
      const since = Date.now() - this.lastForegroundEnd;
      if (since >= quietMs) return;
      await delay(quietMs - since);
      // Loop re-checks: a navigation may have started during the wait.
    }
  }
}

export const adbGate = new AdbGate();
