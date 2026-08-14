import { deviceStore } from '$stores/device.svelte';

/**
 * Runs `load(serial)` when a device becomes ready, and again whenever the
 * selected device changes. Fixes two bug classes in one place:
 *   - the mount-vs-device-selection race (a page mounts before a device is
 *     picked → the one-shot `onMount` fetch does nothing and never retries),
 *   - stale data after switching devices (guards like `!loadedAt` or
 *     `packages.length === 0` never re-fire for the new device).
 *
 * Call once at the top level of a component's <script>:
 *   onDeviceReady((serial) => refresh());
 *
 * It only fires when a device is actually connected (state === 'device') and
 * only once per serial, so it never spams ADB.
 */
export function onDeviceReady(load: (serial: string) => void): void {
  let lastSerial = '';
  $effect(() => {
    const d = deviceStore.selected;
    const serial = d?.state === 'device' ? d.serial : '';
    if (serial && serial !== lastSerial) {
      lastSerial = serial;
      load(serial);
    }
  });
}
