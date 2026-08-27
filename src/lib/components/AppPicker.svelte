<script lang="ts">
  import AppName from './AppName.svelte';
  import { i18n } from '$stores/i18n.svelte';

  // Themed, searchable app picker with icons. Replaces native <select> popups
  // (which render as light OS widgets on Windows and can't be themed). Shared so
  // every "pick an app" list in the app looks and behaves the same.
  interface Option { pkg: string; label: string; }
  interface Props {
    options?: Option[];
    placeholder?: string;
    value?: string;
  }
  let { options = [], placeholder = '', value = $bindable('') }: Props = $props();

  let open = $state(false);
  let filter = $state('');

  const filtered = $derived.by(() => {
    const q = filter.trim().toLowerCase();
    if (!q) return options;
    return options.filter((o) => o.label.toLowerCase().includes(q) || o.pkg.toLowerCase().includes(q));
  });
  const selectedLabel = $derived(value ? (options.find((o) => o.pkg === value)?.label ?? value) : '');

  function choose(pkg: string): void {
    value = pkg;
    open = false;
    filter = '';
  }

  $effect(() => {
    if (!open) return;
    const onClick = (e: MouseEvent) => { if (!(e.target as HTMLElement).closest('.ap-combo')) open = false; };
    const onKey = (e: KeyboardEvent) => { if (e.key === 'Escape') open = false; };
    window.addEventListener('click', onClick);
    window.addEventListener('keydown', onKey);
    return () => { window.removeEventListener('click', onClick); window.removeEventListener('keydown', onKey); };
  });
</script>

<div class="ap-combo">
  <button type="button" class="ap-trigger" onclick={() => (open = !open)}>
    <span class:placeholder={!value}>{value ? selectedLabel : placeholder}</span>
    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="6 9 12 15 18 9"/></svg>
  </button>
  {#if open}
    <div class="ap-panel">
      <input class="ap-search" bind:value={filter} placeholder={i18n.t('Search…')} spellcheck="false" autocomplete="off" />
      <div class="ap-list">
        {#each filtered as o (o.pkg)}
          <button type="button" class="ap-item" onclick={() => choose(o.pkg)}>
            <AppName package={o.pkg} size="sm" hidePackage inline />
            <span class="ap-pkg mono">{o.pkg}</span>
          </button>
        {/each}
        {#if filtered.length === 0}<div class="ap-empty muted small">{i18n.t('No apps')}</div>{/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .ap-combo { position: relative; flex: 1; }
  .ap-trigger { width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; padding: 0.5rem 0.7rem; background: var(--bg-2); border: 1px solid var(--border); border-radius: var(--radius); color: var(--fg-0); cursor: pointer; text-align: left; font-size: 13.5px; }
  .ap-trigger:hover { border-color: var(--border-hover); }
  .ap-trigger .placeholder { color: var(--fg-3); }
  .ap-panel { position: absolute; top: calc(100% + 4px); left: 0; right: 0; z-index: 50; background: var(--bg-1); border: 1px solid var(--border); border-radius: var(--radius); box-shadow: 0 12px 32px rgba(0, 0, 0, 0.5); overflow: hidden; }
  .ap-search { width: 100%; border: none; border-bottom: 1px solid var(--border); background: var(--bg-2); color: var(--fg-0); padding: 0.5rem 0.7rem; border-radius: 0; }
  .ap-list { max-height: 280px; overflow-y: auto; }
  .ap-item { width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 0.6rem; padding: 0.4rem 0.7rem; background: none; border: none; cursor: pointer; text-align: left; }
  .ap-item:hover { background: var(--bg-3); }
  .ap-pkg { color: var(--fg-3); font-size: 11px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex-shrink: 0; max-width: 45%; }
  .ap-empty { padding: 0.6rem 0.7rem; }
</style>
