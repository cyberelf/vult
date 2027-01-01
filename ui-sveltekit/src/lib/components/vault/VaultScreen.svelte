<script lang="ts">
  import { vaultStore } from '$lib/stores/vault';
  import { updates } from '$lib/stores/updates';
  import { Button } from '$lib/components/ui/shadcn/button';
  import { Lock, Tag, Settings } from 'lucide-svelte';
  import SearchBar from './SearchBar.svelte';
  import KeyTable from './KeyTable.svelte';
  import EmptyState from './EmptyState.svelte';
  import { uiStore } from '$lib/stores/ui';
  import { filteredKeys } from '$lib/stores/vault';
  import { isKeyModalOpen, isViewKeyModalOpen, isDeleteModalOpen } from '$lib/stores/ui';
  import KeyModal from '$lib/components/modals/KeyModal.svelte';
  import ViewKeyModal from '$lib/components/modals/ViewKeyModal.svelte';
  import DeleteModal from '$lib/components/modals/DeleteModal.svelte';
  import SettingsModal from '$lib/components/modals/SettingsModal.svelte';
  import ThemeToggle from '$lib/components/ui/ThemeToggle.svelte';

  // Version is injected at build time from tauri.conf.json (see app.d.ts)
  const VERSION = __APP_VERSION__;

  let settingsOpen = $state(false);
</script>

<div class="vault-container container max-w-[1200px] mx-auto px-4 py-8 space-y-6">
  <!-- Header -->
  <header class="flex justify-between items-center">
    <div>
      <div class="flex items-center gap-3">
        <h1 class="text-3xl font-bold">API Keys</h1>
        <span class="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-xs font-medium bg-primary/10 text-primary border border-primary/20">
          <Tag class="w-3 h-3" />
          v{VERSION}
        </span>
      </div>
      <p class="text-muted-foreground">Manage your encrypted API keys</p>
    </div>
    <div class="flex gap-3 items-center">
      <ThemeToggle />
      <Button
        variant="secondary"
        onclick={() => settingsOpen = true}
      >
        <Settings class="w-4 h-4 mr-2" />
        Settings
      </Button>
      <Button
        variant="primary"
        onclick={() => uiStore.openModal('key', null)}
      >
        + Add Key
      </Button>
      <Button
        variant="secondary"
        onclick={() => vaultStore.lock()}
      >
        <Lock class="w-4 h-4 mr-2" />
        Lock
      </Button>
    </div>
  </header>

  {#if $updates.status === 'available' && !$updates.dismissed}
    <div class="flex flex-wrap items-center gap-3 rounded-lg border border-primary/30 bg-primary/5 px-4 py-3" role="status">
      <span class="flex-1 text-sm font-medium">Vult v{$updates.offer?.version} is available</span>
      <Button size="sm" variant="ghost" onclick={updates.dismiss}>Later</Button>
      <Button size="sm" variant="primary" onclick={updates.review}>Review update</Button>
    </div>
  {/if}

  <!-- Search Bar -->
  <SearchBar />

  <!-- Keys List -->
  {#if $filteredKeys.length === 0}
    <EmptyState />
  {:else}
    <KeyTable />
  {/if}
</div>

<!-- Modals -->
<KeyModal open={$isKeyModalOpen} mode={$uiStore.keyModalMode} keyData={$uiStore.activeKeyId ? $filteredKeys.find(k => k.id === $uiStore.activeKeyId) : undefined} />
<ViewKeyModal open={$isViewKeyModalOpen} keyData={$filteredKeys.find(k => k.id === $uiStore.activeKeyId)!} />
<DeleteModal open={$isDeleteModalOpen} keyData={$filteredKeys.find(k => k.id === $uiStore.activeKeyId)!} />
<SettingsModal bind:open={settingsOpen} onClose={() => settingsOpen = false} />
