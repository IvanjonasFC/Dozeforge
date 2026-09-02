<script lang="ts">
  import '../styles/global.css';
  import { onMount, onDestroy } from 'svelte';
  import { page } from '$app/state';
  import { goto } from '$app/navigation';
  import { deviceStore } from '$stores/device.svelte';
  import { labelStore } from '$stores/labels.svelte';
  import { i18n } from '$stores/i18n.svelte';
  import { themeStore } from '$stores/theme.svelte';
  import { warmCache } from '$stores/adb';
  import DevicePicker from '$components/DevicePicker.svelte';
  import CommandPalette from '$components/CommandPalette.svelte';
  import AppDetailsModal from '$components/AppDetailsModal.svelte';
  import Toaster from '$components/Toaster.svelte';
  import { open as openExternal } from '@tauri-apps/plugin-shell';

  // Enlaces de marca (abren en el navegador del sistema, no en el webview).
  const PORTFOLIO_URL = 'https://ivanjonasfc.dev';
  const GITHUB_URL = 'https://github.com/IvanjonasFC';
  function openLink(url: string) { openExternal(url).catch(() => { try { window.open(url, '_blank'); } catch { /* ignore */ } }); }

  let { children } = $props();

  // One-time first-run safety disclaimer (persisted in localStorage).
  let showDisclaimer = $state(false);
  onMount(() => {
    try { if (localStorage.getItem('df_disclaimer_v1') !== '1') showDisclaimer = true; } catch { /* storage blocked */ }
  });
  function ackDisclaimer() {
    try { localStorage.setItem('df_disclaimer_v1', '1'); } catch { /* ignore */ }
    showDisclaimer = false;
  }

  // Warm other tabs' data in the background so switching feels instant. Runs
  // once per connected device; sequential + paced so it never hurts fluidity.
  $effect(() => {
    const d = deviceStore.selected;
    if (d?.state === 'device') warmCache(d.serial);
  });

  // App version shown in the sidebar footer (kept in sync with tauri.conf.json).
  let appVersion = $state('');
  onMount(async () => {
    try {
      const { getVersion } = await import('@tauri-apps/api/app');
      appVersion = await getVersion();
    } catch { /* non-Tauri / dev fallback */ }
  });

  type NavItem = { href: string; label: string; icon: string };
  type NavSection = { label: string; items: NavItem[] };

  // Nav icons: Phosphor "Bold" weight (256x256, fill-based). https://phosphoricons.com — MIT.
  const ICON = {
    overview: '<path d="M100,36H56A20,20,0,0,0,36,56v44a20,20,0,0,0,20,20h44a20,20,0,0,0,20-20V56A20,20,0,0,0,100,36ZM96,96H60V60H96ZM200,36H156a20,20,0,0,0-20,20v44a20,20,0,0,0,20,20h44a20,20,0,0,0,20-20V56A20,20,0,0,0,200,36Zm-4,60H160V60h36Zm-96,40H56a20,20,0,0,0-20,20v44a20,20,0,0,0,20,20h44a20,20,0,0,0,20-20V156A20,20,0,0,0,100,136Zm-4,60H60V160H96Zm104-60H156a20,20,0,0,0-20,20v44a20,20,0,0,0,20,20h44a20,20,0,0,0,20-20V156A20,20,0,0,0,200,136Zm-4,60H160V160h36Z"/>',
    fleet: '<path d="M234.36,170A12,12,0,0,1,230,186.37l-96,56a12,12,0,0,1-12.1,0l-96-56a12,12,0,0,1,12.09-20.74l90,52.48L218,165.63A12,12,0,0,1,234.36,170ZM218,117.63,128,170.11,38.05,117.63A12,12,0,0,0,26,138.37l96,56a12,12,0,0,0,12.1,0l96-56A12,12,0,0,0,218,117.63ZM20,80a12,12,0,0,1,6-10.37l96-56a12.06,12.06,0,0,1,12.1,0l96,56a12,12,0,0,1,0,20.74l-96,56a12,12,0,0,1-12.1,0l-96-56A12,12,0,0,1,20,80Zm35.82,0L128,122.11,200.18,80,128,37.89Z"/>',
    sleep: '<path d="M236.37,139.4a12,12,0,0,0-12-3A84.07,84.07,0,0,1,119.6,31.59a12,12,0,0,0-15-15A108.86,108.86,0,0,0,49.69,55.07,108,108,0,0,0,136,228a107.09,107.09,0,0,0,64.93-21.69,108.86,108.86,0,0,0,38.44-54.94A12,12,0,0,0,236.37,139.4Zm-49.88,47.74A84,84,0,0,1,68.86,69.51,84.93,84.93,0,0,1,92.27,48.29Q92,52.13,92,56A108.12,108.12,0,0,0,200,164q3.87,0,7.71-.27A84.79,84.79,0,0,1,186.49,187.14Z"/>',
    battery: '<path d="M196,52H28A28,28,0,0,0,0,80v96a28,28,0,0,0,28,28H196a28,28,0,0,0,28-28V80A28,28,0,0,0,196,52Zm4,124a4,4,0,0,1-4,4H28a4,4,0,0,1-4-4V80a4,4,0,0,1,4-4H196a4,4,0,0,1,4,4Zm56-72v48a12,12,0,0,1-24,0V104a12,12,0,0,1,24,0ZM142.38,122a12,12,0,0,1,0,12l-16,28a12,12,0,1,1-20.84-11.9L111.32,140H100a12,12,0,0,1-10.42-18l16-28A12,12,0,0,1,126.42,106l-5.74,10H132A12,12,0,0,1,142.38,122Z"/>',
    storage: '<path d="M208,36H48A20,20,0,0,0,28,56V200a20,20,0,0,0,20,20H208a20,20,0,0,0,20-20V56A20,20,0,0,0,208,36Zm-4,24v56H52V60ZM52,196V140H204v56ZM160,88a16,16,0,1,1,16,16A16,16,0,0,1,160,88Zm32,80a16,16,0,1,1-16-16A16,16,0,0,1,192,168Z"/>',
    network: '<path d="M128,20A108,108,0,1,0,236,128,108.12,108.12,0,0,0,128,20Zm0,187a113.4,113.4,0,0,1-20.39-35h40.82a116.94,116.94,0,0,1-10,20.77A108.61,108.61,0,0,1,128,207Zm-26.49-59a135.42,135.42,0,0,1,0-40h53a135.42,135.42,0,0,1,0,40ZM44,128a83.49,83.49,0,0,1,2.43-20H77.25a160.63,160.63,0,0,0,0,40H46.43A83.49,83.49,0,0,1,44,128Zm84-79a113.4,113.4,0,0,1,20.39,35H107.59a116.94,116.94,0,0,1,10-20.77A108.61,108.61,0,0,1,128,49Zm50.73,59h30.82a83.52,83.52,0,0,1,0,40H178.75a160.63,160.63,0,0,0,0-40Zm20.77-24H173.71a140.82,140.82,0,0,0-15.5-34.36A84.51,84.51,0,0,1,199.52,84ZM97.79,49.64A140.82,140.82,0,0,0,82.29,84H56.48A84.51,84.51,0,0,1,97.79,49.64ZM56.48,172H82.29a140.82,140.82,0,0,0,15.5,34.36A84.51,84.51,0,0,1,56.48,172Zm101.73,34.36A140.82,140.82,0,0,0,173.71,172h25.81A84.51,84.51,0,0,1,158.21,206.36Z"/>',
    system: '<path d="M140,124v92a12,12,0,0,1-24,0V124a12,12,0,0,1,24,0Zm60,68a12,12,0,0,0-12,12v12a12,12,0,0,0,24,0V204A12,12,0,0,0,200,192Zm24-40H212V40a12,12,0,0,0-24,0V152H176a12,12,0,0,0,0,24h48a12,12,0,0,0,0-24ZM56,160a12,12,0,0,0-12,12v44a12,12,0,0,0,24,0V172A12,12,0,0,0,56,160Zm24-40H68V40a12,12,0,0,0-24,0v80H32a12,12,0,0,0,0,24H80a12,12,0,0,0,0-24Zm72-48H140V40a12,12,0,0,0-24,0V72H104a12,12,0,0,0,0,24h48a12,12,0,0,0,0-24Z"/>',
    apps: '<path d="M216,36H40A20,20,0,0,0,20,56V200a20,20,0,0,0,20,20H216a20,20,0,0,0,20-20V56A20,20,0,0,0,216,36Zm-4,160H44V60H212ZM60,92a16,16,0,1,1,16,16A16,16,0,0,1,60,92Zm48,0a16,16,0,1,1,16,16A16,16,0,0,1,108,92Z"/>',
    files: '<path d="M216,68H133.39l-26-29.29a20,20,0,0,0-15-6.71H40A20,20,0,0,0,20,52V200.62A19.41,19.41,0,0,0,39.38,220H216.89A19.13,19.13,0,0,0,236,200.89V88A20,20,0,0,0,216,68ZM44,56H90.61l10.67,12H44ZM212,196H44V92H212Z"/>',
    backup: '<path d="M224,44H32A20,20,0,0,0,12,64V88a20,20,0,0,0,16,19.6V192a20,20,0,0,0,20,20H208a20,20,0,0,0,20-20V107.6A20,20,0,0,0,244,88V64A20,20,0,0,0,224,44ZM36,68H220V84H36ZM52,188V108H204v80Zm112-52a12,12,0,0,1-12,12H104a12,12,0,0,1,0-24h48A12,12,0,0,1,164,136Z"/>',
    telemetry: '<path d="M244,128a12,12,0,0,1-12,12H207.42l-36.69,73.37A12,12,0,0,1,160,220h-.6a12,12,0,0,1-10.61-7.72L95,71.15,66.92,133A12,12,0,0,1,56,140H24a12,12,0,0,1,0-24H48.27L85.08,35a12,12,0,0,1,22.13.7l54.28,142.46,27.78-55.56A12,12,0,0,1,200,116h32A12,12,0,0,1,244,128Z"/>',
    tools: '<path d="M72.5,150.63,100.79,128,72.5,105.37a12,12,0,1,1,15-18.74l40,32a12,12,0,0,1,0,18.74l-40,32a12,12,0,0,1-15-18.74ZM144,172h32a12,12,0,0,0,0-24H144a12,12,0,0,0,0,24ZM236,56V200a20,20,0,0,1-20,20H40a20,20,0,0,1-20-20V56A20,20,0,0,1,40,36H216A20,20,0,0,1,236,56Zm-24,4H44V196H212Z"/>',
    safety: '<path d="M208,36H48A20,20,0,0,0,28,56v56c0,54.29,26.32,87.22,48.4,105.29,23.71,19.39,47.44,26,48.44,26.29a12.1,12.1,0,0,0,6.32,0c1-.28,24.73-6.9,48.44-26.29,22.08-18.07,48.4-51,48.4-105.29V56A20,20,0,0,0,208,36Zm-4,76c0,35.71-13.09,64.69-38.91,86.15A126.28,126.28,0,0,1,128,219.38a126.14,126.14,0,0,1-37.09-21.23C65.09,176.69,52,147.71,52,112V60H204ZM79.51,144.49a12,12,0,1,1,17-17L112,143l47.51-47.52a12,12,0,0,1,17,17l-56,56a12,12,0,0,1-17,0Z"/>',
    recovery: '<path d="M128,20A108,108,0,1,0,236,128,108.12,108.12,0,0,0,128,20Zm44.25,135.28a51.89,51.89,0,0,0,0-54.56l23-23a83.84,83.84,0,0,1,0,100.56ZM100,128a28,28,0,1,1,28,28A28,28,0,0,1,100,128Zm78.28-67.25-23,23a51.89,51.89,0,0,0-54.56,0l-23-23a83.84,83.84,0,0,1,100.56,0Zm-117.53,17,23,23a51.89,51.89,0,0,0,0,54.56l-23,23a83.84,83.84,0,0,1,0-100.56Zm17,117.53,23-23a51.89,51.89,0,0,0,54.56,0l23,23a83.84,83.84,0,0,1-100.56,0Z"/>',
    toolbox: '<path d="M224,64H180V56a28,28,0,0,0-28-28H104A28,28,0,0,0,76,56v8H32A20,20,0,0,0,12,84V192a20,20,0,0,0,20,20H224a20,20,0,0,0,20-20V84A20,20,0,0,0,224,64ZM100,56a4,4,0,0,1,4-4h48a4,4,0,0,1,4,4v8H100ZM220,88v32H196v-4a12,12,0,0,0-24,0v4H84v-4a12,12,0,0,0-24,0v4H36V88ZM36,188V144H60v4a12,12,0,0,0,24,0v-4h88v4a12,12,0,0,0,24,0v-4h24v44Z"/>'
  };

  const sections: NavSection[] = [
    { label: 'Menu', items: [
      { href: '/',           label: 'Overview',      icon: ICON.overview },
      { href: '/fleet/',     label: 'Fleet',         icon: ICON.fleet }
    ]},
    { label: 'Optimize', items: [
      { href: '/sleep/',     label: 'Doze & Sleep',  icon: ICON.sleep },
      { href: '/battery/',   label: 'Battery',       icon: ICON.battery },
      { href: '/storage/',   label: 'Storage',       icon: ICON.storage },
      { href: '/network/',   label: 'Network & DNS', icon: ICON.network },
      { href: '/system/',    label: 'System Tweaks', icon: ICON.system }
    ]},
    { label: 'Manage', items: [
      { href: '/apps/',      label: 'App Manager',   icon: ICON.apps },
      { href: '/files/',     label: 'File Manager',  icon: ICON.files },
      { href: '/backup/',    label: 'Backup & Restore', icon: ICON.backup }
    ]},
    { label: 'Safety', items: [
      { href: '/safety/',    label: 'Profiles & Snapshots', icon: ICON.safety },
      { href: '/recovery/',  label: 'Recovery',             icon: ICON.recovery }
    ]},
    { label: 'Diagnostics', items: [
      { href: '/telemetry/', label: 'Telemetry',     icon: ICON.telemetry },
      { href: '/tools/',     label: 'Logs & Tools',  icon: ICON.tools },
      { href: '/toolbox/',   label: 'Toolbox',       icon: ICON.toolbox }
    ]}
  ];

  let collapsed = $state(false);
  let paletteOpen = $state(false);
  let maximized = $state(false);

  // ─── Custom window chrome (frameless) ──────────────────────────────────
  async function win() {
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    return getCurrentWindow();
  }
  async function winMinimize() { (await win()).minimize(); }
  async function winToggleMax() { const w = await win(); await w.toggleMaximize(); maximized = await w.isMaximized(); }
  async function winClose() { (await win()).close(); }
  async function startResize(dir: string) {
    const w = await win();
    // ResizeDirection string values accepted by Tauri v2.
    await (w as unknown as { startResizeDragging: (d: string) => Promise<void> }).startResizeDragging(dir);
  }

  function onKey(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key === 'k') {
      e.preventDefault();
      paletteOpen = !paletteOpen;
    }
  }

  onMount(() => {
    themeStore.apply();
    deviceStore.refresh();
    window.addEventListener('keydown', onKey);
    // Track maximize state so the button icon reflects it.
    (async () => {
      try {
        const w = await win();
        maximized = await w.isMaximized();
        await w.onResized(async () => { maximized = await w.isMaximized(); });
      } catch { /* not running under Tauri */ }
    })();
  });
  onDestroy(() => {
    window.removeEventListener('keydown', onKey);
  });

  // Opportunistic background hydration of app labels once a device is selected.
  $effect(() => {
    const dev = deviceStore.selected;
    if (dev && dev.state === 'device') {
      labelStore.hydrate(dev.serial);
    }
  });
</script>

<div class="app" class:collapsed>
  <!-- ─── Sidebar ─────────────────────────────────────── -->
  <aside class="sidebar">
    <div class="brand" data-tauri-drag-region>
      <a href="/" class="brand-link" title="DozeForge">
        <span class="brand-mark" aria-hidden="true">
          <img src="/logo.png?v=5" width="28" height="28" alt="DozeForge" />
        </span>
        {#if !collapsed}<span class="brand-text">DozeForge</span>{/if}
      </a>
      <button class="collapse-btn" onclick={() => collapsed = !collapsed} title={collapsed ? i18n.t('Expand') : i18n.t('Collapse')} aria-label="Toggle sidebar">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          {#if collapsed}<polyline points="9 18 15 12 9 6"/>{:else}<polyline points="15 18 9 12 15 6"/>{/if}
        </svg>
      </button>
    </div>

    <nav class="nav" aria-label="Main navigation">
      {#each sections as section (section.label)}
        <div class="nav-section">
          {#if !collapsed}<div class="nav-section-label">{i18n.t(section.label)}</div>{/if}
          {#each section.items as item (item.href)}
            <a
              href={item.href}
              class="nav-item"
              class:active={page.url.pathname === item.href}
              onclick={() => goto(item.href)}
              title={i18n.t(item.label)}
            >
              <svg class="nav-icon" viewBox="0 0 256 256" fill="currentColor">
                {@html item.icon}
              </svg>
              {#if !collapsed}<span class="nav-label">{i18n.t(item.label)}</span>{/if}
            </a>
          {/each}
        </div>
      {/each}
    </nav>

    <div class="sidebar-foot">
      {#if deviceStore.hasRootAccess}
        <button
          class="foot-btn"
          class:active={deviceStore.rootMode}
          onclick={() => deviceStore.toggleRootMode()}
          title={i18n.t('Toggle Root Mode (Access /data/data)')}
        >
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>
          </svg>
          {#if !collapsed}<span>{i18n.t('Root Mode')}</span>{/if}
        </button>
      {/if}
      {#if appVersion}
        <span class="app-version" title="DozeForge v{appVersion}">{collapsed ? `v${appVersion.split('-')[0]}` : `v${appVersion}`}</span>
      {/if}
    </div>
  </aside>

  <!-- ─── Main column ─────────────────────────────────── -->
  <div class="main-col">
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <header class="topbar" data-tauri-drag-region ondblclick={(e) => { if (e.target === e.currentTarget) winToggleMax(); }}>
      <div class="topbar-left">
        <DevicePicker />
        <button class="search" onclick={() => paletteOpen = true} aria-label={i18n.t('Open command palette')}>
          <svg width="15" height="15" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6">
            <circle cx="7" cy="7" r="5"/><path d="M11 11l3 3" stroke-linecap="round"/>
          </svg>
          <span class="search-text">{i18n.t('Search or jump to…')}</span>
          <span class="kbd mono">Ctrl K</span>
        </button>
      </div>

      <div class="topbar-right">
        <button
          class="icon-btn"
          onclick={() => themeStore.toggle()}
          title={i18n.t('Toggle light / dark theme')}
          aria-label="Toggle theme"
        >
          {#if themeStore.theme !== 'light'}
            <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
              <circle cx="12" cy="12" r="5" fill="currentColor"/>
              <path class="rays" d="M12 1v3M12 20v3M4.2 4.2l2.1 2.1M17.7 17.7l2.1 2.1M1 12h3M20 12h3M4.2 19.8l2.1-2.1M17.7 6.3l2.1-2.1"/>
            </svg>
          {:else}
            <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M21 12.8A9 9 0 1 1 11.2 3 7 7 0 0 0 21 12.8z" fill="currentColor"/>
            </svg>
          {/if}
        </button>
        <button
          class="lang-btn"
          onclick={() => i18n.toggle()}
          title={i18n.t('Change Language (English / Español)')}
        >
          {i18n.lang === 'es' ? 'ES' : 'EN'}
        </button>
        <a
          class="icon-btn"
          href={PORTFOLIO_URL}
          onclick={(e) => { e.preventDefault(); openLink(PORTFOLIO_URL); }}
          title={i18n.t('Portfolio')}
          aria-label="Portfolio"
        >
          <svg viewBox="0 0 256 256" fill="currentColor" aria-hidden="true"><path d="M200,64V168a8,8,0,0,1-16,0V83.31L69.66,197.66a8,8,0,0,1-11.32-11.32L172.69,72H88a8,8,0,0,1,0-16H192A8,8,0,0,1,200,64Z"/></svg>
        </a>
        <a
          class="icon-btn"
          href={GITHUB_URL}
          onclick={(e) => { e.preventDefault(); openLink(GITHUB_URL); }}
          title="GitHub"
          aria-label="GitHub"
        >
          <svg viewBox="0 0 256 256" fill="currentColor" aria-hidden="true"><path d="M208.31,75.68A59.78,59.78,0,0,0,202.93,28,8,8,0,0,0,196,24a59.75,59.75,0,0,0-48,24H124A59.75,59.75,0,0,0,76,24a8,8,0,0,0-6.93,4,59.78,59.78,0,0,0-5.38,47.68A58.14,58.14,0,0,0,56,104v8a56.06,56.06,0,0,0,48.44,55.47A39.8,39.8,0,0,0,96,192v8H72a24,24,0,0,1-24-24A40,40,0,0,0,8,136a8,8,0,0,0,0,16,24,24,0,0,1,24,24,40,40,0,0,0,40,40H96v16a8,8,0,0,0,16,0V192a24,24,0,0,1,48,0v40a8,8,0,0,0,16,0V192a39.8,39.8,0,0,0-8.44-24.53A56.06,56.06,0,0,0,216,112v-8A58.14,58.14,0,0,0,208.31,75.68ZM200,112a40,40,0,0,1-40,40H112a40,40,0,0,1-40-40v-8a41.74,41.74,0,0,1,6.9-22.48A8,8,0,0,0,80,73.83a43.81,43.81,0,0,1,.79-33.58,43.88,43.88,0,0,1,32.32,20.06A8,8,0,0,0,119.82,64h32.35a8,8,0,0,0,6.74-3.69,43.87,43.87,0,0,1,32.32-20.06A43.81,43.81,0,0,1,192,73.83a8.09,8.09,0,0,0,1,7.65A41.72,41.72,0,0,1,200,104Z"/></svg>
        </a>
      </div>

      <div class="win-controls">
        <button class="win-btn" onclick={winMinimize} aria-label={i18n.t('Minimize')} title={i18n.t('Minimize')}>
          <svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.3"><line x1="2" y1="6" x2="10" y2="6"/></svg>
        </button>
        <button class="win-btn" onclick={winToggleMax} aria-label={i18n.t('Maximize')} title={i18n.t('Maximize')}>
          {#if maximized}
            <svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.3"><rect x="2.5" y="3.5" width="6" height="6" rx="1"/><path d="M4.5 3.5V2.5h5v5h-1"/></svg>
          {:else}
            <svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.3"><rect x="2.5" y="2.5" width="7" height="7" rx="1"/></svg>
          {/if}
        </button>
        <button class="win-btn close" onclick={winClose} aria-label={i18n.t('Close')} title={i18n.t('Close')}>
          <svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.3"><path d="M3 3l6 6M9 3l-6 6"/></svg>
        </button>
      </div>
    </header>

    {#if deviceStore.error}
      <div class="topbar-error">{deviceStore.error}</div>
    {/if}

    <main>
      <div class="content">
        {@render children?.()}
      </div>
    </main>
  </div>

  <CommandPalette bind:open={paletteOpen} onNavigate={(href) => { paletteOpen = false; goto(href); }} />
  <AppDetailsModal />
  <Toaster />

  {#if showDisclaimer}
    <div class="disclaimer-backdrop" role="dialog" aria-modal="true">
      <div class="disclaimer-box">
        <h2>{i18n.t('Before you start')}</h2>
        <p>{i18n.t("DozeForge's core optimizer is no-root and reversible. But the Recovery and Root tools can flash partitions, switch slots, set SELinux permissive and write to the kernel.")}</p>
        <p class="warn">{i18n.t('Misuse — or a wrong or interrupted flash — can brick your device, void your warranty, or break banking apps. Use it at your own risk; the authors accept no liability.')}</p>
        <button class="primary" onclick={ackDisclaimer}>{i18n.t('I understand and accept')}</button>
      </div>
    </div>
  {/if}

  {#if !maximized}
    <!-- Frameless window resize handles (edges + corners). -->
    <div class="rz rz-t"  onmousedown={() => startResize('North')}     role="presentation"></div>
    <div class="rz rz-b"  onmousedown={() => startResize('South')}     role="presentation"></div>
    <div class="rz rz-l"  onmousedown={() => startResize('West')}      role="presentation"></div>
    <div class="rz rz-r"  onmousedown={() => startResize('East')}      role="presentation"></div>
    <div class="rz rz-tl" onmousedown={() => startResize('NorthWest')} role="presentation"></div>
    <div class="rz rz-tr" onmousedown={() => startResize('NorthEast')} role="presentation"></div>
    <div class="rz rz-bl" onmousedown={() => startResize('SouthWest')} role="presentation"></div>
    <div class="rz rz-br" onmousedown={() => startResize('SouthEast')} role="presentation"></div>
  {/if}
</div>

<style>
  .disclaimer-backdrop {
    position: fixed; inset: 0; z-index: 3000;
    display: flex; align-items: center; justify-content: center;
    background: rgba(0, 0, 0, 0.62); backdrop-filter: blur(2px); padding: 1.5rem;
  }
  .disclaimer-box {
    max-width: 460px; background: var(--bg-2); border: 1px solid var(--border-strong);
    border-radius: 16px; padding: 1.5rem; box-shadow: var(--shadow-lg);
  }
  .disclaimer-box h2 { margin: 0 0 0.7rem; font-size: 1.2rem; color: var(--fg-0); letter-spacing: -0.02em; }
  .disclaimer-box p { margin: 0 0 0.7rem; font-size: var(--font-size-sm); color: var(--fg-2); line-height: 1.55; }
  .disclaimer-box p.warn { color: var(--warn); }
  .disclaimer-box .primary { width: 100%; margin-top: 0.5rem; }

    .app {
    display: flex;
    height: 100vh;
    overflow: hidden;
    position: relative;
    z-index: 1;
    background-color: transparent;
    background-image:
      linear-gradient(to right, var(--grid-line) 1px, transparent 1px),
      linear-gradient(to bottom, var(--grid-line) 1px, transparent 1px);
    background-size: 32px 32px, 32px 32px;
  }

  /* ─── Sidebar ─────────────────────────────────────── */
  .sidebar {
    width: 232px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    background: var(--glass);
    backdrop-filter: var(--glass-blur);
    -webkit-backdrop-filter: var(--glass-blur);
    border-right: none;
    transition: width var(--t-base);
  }
  .app.collapsed .sidebar { width: 66px; }

  .brand {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    height: 60px;
    padding: 0 0.85rem 0 1.05rem;
    flex-shrink: 0;
  }
  .brand-link { display: flex; align-items: center; gap: 0.6rem; text-decoration: none; overflow: hidden; }
  .brand-link:hover { text-decoration: none; }
  .brand-mark { display: flex; flex-shrink: 0; }
  .brand-text {
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 1rem;
    letter-spacing: 0.01em;
    white-space: nowrap;
    background: var(--accent-gradient);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }
  .collapse-btn {
    display: flex; align-items: center; justify-content: center;
    width: 26px; height: 26px; padding: 0;
    background: transparent; border: 1px solid var(--hairline);
    border-radius: 6px; color: var(--fg-3); cursor: pointer; flex-shrink: 0;
  }
  .collapse-btn:hover { color: var(--fg-1); border-color: var(--border-strong); background: var(--bg-2); }
  /* Collapsed: the brand row becomes just the centered expand toggle (the logo
     hides), so nothing stacks awkwardly and the control stays obvious. */
  .app.collapsed .brand { justify-content: center; padding: 0; }
  .app.collapsed .brand-link { display: none; }
  .app.collapsed .collapse-btn { width: 34px; height: 34px; }

  .nav {
    flex: 1;
    overflow-y: auto;
    padding: 0.35rem 0.6rem 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }
  .nav-section { display: flex; flex-direction: column; gap: 2px; }
  .nav-section-label {
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.09em;
    text-transform: uppercase;
    color: var(--fg-3);
    padding: 0.9rem 0.65rem 0.35rem;
  }
  .nav-item {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    padding: 0.5rem 0.65rem;
    border-radius: var(--radius);
    color: var(--fg-2);
    font-size: 13.5px;
    font-weight: 500;
    text-decoration: none;
    white-space: nowrap;
    position: relative;
    transition: background var(--t-fast), color var(--t-fast);
  }
  .nav-item:hover { background: var(--chrome-hover); color: var(--fg-0); text-decoration: none; }
  .nav-item.active {
    background: var(--accent-soft);
    color: var(--accent);
  }
  .nav-item.active::before {
    content: '';
    position: absolute;
    left: -0.6rem;
    top: 50%;
    transform: translateY(-50%);
    width: 3px;
    height: 60%;
    border-radius: 0 99px 99px 0;
    background: var(--accent-gradient);
    box-shadow: 0 0 12px var(--accent-glow);
  }
  .nav-icon { width: 18px; height: 18px; flex-shrink: 0; }
  .nav-label { overflow: hidden; text-overflow: ellipsis; }

  .app.collapsed .nav { padding: 0.35rem 0.5rem 1rem; align-items: center; }
  .app.collapsed .nav-item { justify-content: center; padding: 0.55rem; width: 42px; }
  .app.collapsed .nav-item.active::before { display: none; }

  .sidebar-foot {
    padding: 0.6rem;
    border-top: 1px solid var(--hairline);
    flex-shrink: 0;
  }
  .app-version {
    display: block;
    margin-top: 0.5rem;
    text-align: center;
    font-size: 10px;
    letter-spacing: 0.04em;
    color: var(--fg-3);
    font-variant-numeric: tabular-nums;
    cursor: default;
  }
  .foot-btn {
    display: flex; align-items: center; gap: 0.6rem;
    width: 100%;
    padding: 0.5rem 0.65rem;
    background: transparent;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--fg-2);
    font-size: 13px;
    cursor: pointer;
  }
  .foot-btn:hover { color: var(--fg-0); border-color: var(--border-strong); }
  .foot-btn.active { background: var(--bad-soft); border-color: rgba(239, 68, 68, 0.4); color: var(--bad); }
  .app.collapsed .foot-btn { justify-content: center; }

  /* ─── Main column ─────────────────────────────────── */
  .main-col {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .topbar {
    display: flex;
    align-items: center;
    gap: 1rem;
    height: 60px;
    min-height: 60px;
    padding: 0 1.5rem;
    background: var(--glass);
    backdrop-filter: var(--glass-blur);
    -webkit-backdrop-filter: var(--glass-blur);
    border-bottom: none;
    flex-shrink: 0;
  }

  .search {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    width: 340px;
    max-width: 42vw;
    height: 38px;
    padding: 0 0.85rem;
    background: var(--chrome-hover);
    border: 1px solid var(--hairline);
    border-radius: var(--radius);
    color: var(--fg-3);
    cursor: pointer;
    transition: border-color var(--t-fast), background var(--t-fast);
    font-size: 13px;
  }
  .search:hover { border-color: var(--border-strong); background: var(--chrome-hover); }
  .search-text { flex: 1; text-align: left; }
  .kbd {
    font-size: 0.66rem;
    color: var(--fg-3);
    border: 1px solid var(--border);
    border-radius: 5px;
    padding: 1px 6px;
    background: var(--bg-1);
  }

  .topbar-left {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }
  .topbar-right {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 0.55rem;
  }
  .icon-btn {
    display: flex; align-items: center; justify-content: center;
    width: 32px; height: 32px;
    padding: 0;
    border-radius: 7px;
    background: var(--chrome-hover);
    border: 1px solid var(--hairline);
    color: var(--fg-1);
    cursor: pointer;
    transition: all var(--t-fast);
  }
  .icon-btn:hover { color: var(--accent); border-color: var(--accent); }
  .icon-btn svg { width: 18px; height: 18px; display: block; fill: currentColor; }
  .icon-btn svg .rays { fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
  .lang-btn {
    display: flex; align-items: center; justify-content: center;
    font-size: 11px; font-weight: 700; font-family: var(--font-mono);
    width: 32px; height: 32px;
    border-radius: 7px;
    background: var(--chrome-hover);
    border: 1px solid var(--hairline);
    color: var(--fg-1);
    cursor: pointer;
    transition: all var(--t-fast);
  }
  .lang-btn:hover { color: var(--accent); border-color: var(--accent); }

  .topbar-error {
    background: var(--bad-soft);
    color: var(--bad);
    padding: 0.4rem 1.5rem;
    font-size: var(--font-size-sm);
    border-bottom: 1px solid rgba(239, 68, 68, 0.2);
    flex-shrink: 0;
  }

  /* ─── Content ─────────────────────────────────────── */
  main {
    flex: 1;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    background: transparent;
  }
  .content {
    flex: 1;
    overflow-y: auto;
    padding: 2rem 2.5rem 3rem;
    max-width: 1500px;
    width: 100%;
    margin: 0 auto;
  }

  /* Only shrink the search on very narrow windows — never auto-collapse the
     sidebar (display scaling made that hide the expand button unexpectedly).
     Collapsing is now fully manual via the toggle in the brand row. */
  @media (max-width: 900px) {
    .search { width: 200px; }
  }

  /* ─── Custom window controls (frameless) ───────────────── */
  .win-controls { display: flex; align-items: center; gap: 2px; margin-left: 0.35rem; position: relative; z-index: 10001; }
  .win-btn {
    display: flex; align-items: center; justify-content: center;
    width: 34px; height: 30px; padding: 0;
    background: transparent; border: none; border-radius: 6px;
    color: var(--fg-2); cursor: pointer; transition: background var(--t-fast), color var(--t-fast);
  }
  .win-btn:hover { background: var(--chrome-hover); color: var(--fg-0); }
  .win-btn.close:hover { background: #E24B4A; color: #fff; }

  /* ─── Resize handles ───────────────────────────────────── */
  .rz { position: fixed; z-index: 10000; }
  .rz-t { top: 0; left: 8px; right: 8px; height: 4px; cursor: ns-resize; }
  .rz-b { bottom: 0; left: 8px; right: 8px; height: 4px; cursor: ns-resize; }
  .rz-l { left: 0; top: 8px; bottom: 8px; width: 4px; cursor: ew-resize; }
  .rz-r { right: 0; top: 8px; bottom: 8px; width: 4px; cursor: ew-resize; }
  .rz-tl { top: 0; left: 0; width: 8px; height: 8px; cursor: nwse-resize; }
  .rz-tr { top: 0; right: 0; width: 8px; height: 8px; cursor: nesw-resize; }
  .rz-bl { bottom: 0; left: 0; width: 8px; height: 8px; cursor: nesw-resize; }
  .rz-br { bottom: 0; right: 0; width: 8px; height: 8px; cursor: nwse-resize; }

  /* ─── BRAND KIT (Forge) — rejilla en chrome + vida en nav ─── */
  .sidebar, .topbar {
    background-image:
      linear-gradient(to right, var(--grid-line) 1px, transparent 1px),
      linear-gradient(to bottom, var(--grid-line) 1px, transparent 1px),
      var(--glass);
    background-size: 32px 32px, 32px 32px, auto;
  }
  .nav-item { transition: background var(--t-fast), color var(--t-fast), transform var(--t-fast); }
  .nav-icon { transition: transform var(--t-fast), color var(--t-fast); }
  .nav-item:hover { transform: translateX(2px); }
  .nav-item:hover .nav-icon { transform: scale(1.18); color: var(--accent); }
  .app.collapsed .nav-item:hover { transform: none; }
  .app.collapsed .nav-item:hover .nav-icon { transform: scale(1.22); color: var(--accent); }

  /* ─── BRAND KIT v4 — grid alineado al viewport + iconos con vida ─── */
  .app { background-attachment: fixed, fixed; }
  .sidebar, .topbar { background-attachment: fixed, fixed, scroll; }
  .icon-btn { transition: background var(--t-fast), color var(--t-fast), border-color var(--t-fast), transform var(--t-fast); }
  .icon-btn:hover { transform: translateY(-2px) scale(1.08); }
  .icon-btn:active { transform: translateY(0) scale(.95); }
  .win-btn { transition: background var(--t-fast), color var(--t-fast), transform var(--t-fast); }
  .win-btn:hover { transform: scale(1.12); }
  .win-btn:active { transform: scale(.9); }
</style>



