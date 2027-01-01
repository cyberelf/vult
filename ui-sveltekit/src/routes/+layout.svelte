<script lang="ts">
  import '../lib/css/app.css';
  import favicon from '$lib/assets/favicon.svg';
  import { onMount, onDestroy } from 'svelte';
  import { vaultStore } from '$lib/stores/vault';
  import { themeStore } from '$lib/stores/theme';
  import Toast from '$lib/components/ui/toast/Toast.svelte';
  import { activityTracker } from '$lib/services/activity';
  import { updates } from '$lib/stores/updates';
  import UpdateDialog from '$lib/components/modals/UpdateDialog.svelte';

  let { children } = $props();

  // Initialize vault state and theme on app load
  onMount(async () => {
    updates.start();
    await vaultStore.initialize();
    // Initialize activity tracking after vault initialization
    await activityTracker.init();
    // Initialize theme
    themeStore.init();
  });

  // Cleanup activity tracking on app unmount
  onDestroy(async () => {
    await activityTracker.destroy();
  });
</script>

<svelte:head>
  <link rel="icon" href={favicon} />
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Vult - Secure API Key Vault</title>
</svelte:head>

<div class="h-screen w-full bg-background text-foreground grid grid-rows-[minmax(0,1fr)] overflow-hidden font-sans antialiased">
  <div class="overflow-auto w-full h-full">
    {@render children()}
  </div>
  <Toast />
  <UpdateDialog />
</div>

<style>
  :global(body) {
    margin: 0;
    padding: 0;
  }
</style>
