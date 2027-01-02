<script lang="ts">
  import { onDestroy } from 'svelte';
  import { filteredKeys, vaultStore } from '$lib/stores/vault';
  import { updates } from '$lib/stores/updates';
  import { Button } from '$lib/components/ui/shadcn/button';
  import { Lock, Plus, Settings } from 'lucide-svelte';
  import SearchBar from './SearchBar.svelte';
  import KeyTable from './KeyTable.svelte';
  import EmptyState from './EmptyState.svelte';
  import { uiStore, inlineEditorCount, isModalOpen, isKeyModalOpen, isViewKeyModalOpen, isDeleteModalOpen } from '$lib/stores/ui';
  import KeyModal from '$lib/components/modals/KeyModal.svelte';
  import ViewKeyModal from '$lib/components/modals/ViewKeyModal.svelte';
  import DeleteModal from '$lib/components/modals/DeleteModal.svelte';
  import SettingsModal from '$lib/components/modals/SettingsModal.svelte';
  import AppHeader from '$lib/components/ui/AppHeader.svelte';

  const viewPreference = 'vult_key_view';
  let grouped = $state(false);
  try {
    grouped = localStorage.getItem(viewPreference) === 'app';
  } catch {
    // Storage may be unavailable in a restricted webview.
  }

  function setGrouped(value: boolean) {
    grouped = value;
    try {
      localStorage.setItem(viewPreference, value ? 'app' : 'list');
    } catch {
      // The view remains usable for the current session.
    }
  }

  let settingsOpen = $state(false);

  // Opening a dialog would blur an inline editor and trigger a save.
  $effect(() => {
    if (!$updates.automatic || $updates.status !== 'available' || $updates.dismissed || $updates.dialog) return;
    if (settingsOpen || $isModalOpen || $vaultStore.loading || !$vaultStore.isUnlocked) return;
    if ($inlineEditorCount > 0) return;
    updates.review();
  });

  onDestroy(uiStore.reset);
</script>

<AppHeader>
  <Button variant="ghost" size="icon" aria-label="Settings" title="Settings" onclick={() => settingsOpen = true}>
    <Settings class="size-[18px]" />
  </Button>
  <div class="mx-1 h-5 border-l sm:mx-2"></div>
  <Button variant="secondary" size="sm" aria-label="Lock vault" title="Lock vault" onclick={() => vaultStore.lock()}>
    <Lock class="size-4" />
    <span class="hidden sm:inline">Lock</span>
  </Button>
</AppHeader>

<main class="page-width space-y-5 py-6 sm:py-8">
  <div class="flex items-center justify-between gap-2">
    <div>
      <div class="flex items-center gap-3">
        <h1 class="text-[26px] font-semibold tracking-tight sm:text-3xl">API Keys</h1>
        <span class="rounded-full bg-accent px-2.5 py-0.5 text-sm font-semibold text-accent-foreground">{$vaultStore.keys.length}</span>
      </div>
      <p class="mt-1 hidden text-sm text-muted-foreground sm:block">Manage your locally encrypted API keys.</p>
    </div>
    <Button variant="primary" onclick={() => uiStore.openModal('key', null)}>
      <Plus class="size-[18px]" /> Add Key
    </Button>
  </div>

  {#if $updates.status === 'available' && !$updates.dismissed && !$updates.dialog}
    <div class="flex flex-wrap items-center gap-3 rounded-lg border border-primary/30 bg-primary/5 px-4 py-3" role="status">
      <span class="flex-1 text-sm font-medium">Vult v{$updates.offer?.version} is available</span>
      <Button size="sm" variant="ghost" onclick={updates.dismiss}>Later</Button>
      <Button size="sm" variant="primary" onclick={updates.review}>Review update</Button>
    </div>
  {/if}

  <section class="overflow-hidden rounded-2xl border bg-card shadow-xs" aria-label="Saved API keys">
    <SearchBar {grouped} {setGrouped} />
    {#if $filteredKeys.length === 0}
      <EmptyState />
    {:else}
      <KeyTable {grouped} />
    {/if}
  </section>
</main>

<!-- Modals -->
<KeyModal open={$isKeyModalOpen} mode={$uiStore.keyModalMode} keyData={$uiStore.activeKeyId ? $filteredKeys.find(k => k.id === $uiStore.activeKeyId) : undefined} />
<ViewKeyModal open={$isViewKeyModalOpen} keyData={$filteredKeys.find(k => k.id === $uiStore.activeKeyId)!} />
<DeleteModal open={$isDeleteModalOpen} keyData={$filteredKeys.find(k => k.id === $uiStore.activeKeyId)!} />
<SettingsModal bind:open={settingsOpen} onClose={() => settingsOpen = false} />
