<script lang="ts">
  // Advanced Tweaks were merged into the System page (Advanced tab). This route
  // now redirects there so there is a single home, the sidebar highlights
  // System, and old links/bookmarks keep working.
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';

  onMount(() => {
    goto('/system/?tab=advanced', { replaceState: true });
  });
</script>
