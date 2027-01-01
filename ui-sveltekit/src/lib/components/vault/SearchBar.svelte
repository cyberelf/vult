<script lang="ts">
  import { filteredKeys, vaultStore } from '$lib/stores/vault';
  import { List, Folder, Search, X } from 'lucide-svelte';

  let { grouped, setGrouped }: {
    grouped: boolean;
    setGrouped: (value: boolean) => void;
  } = $props();

  let field: HTMLInputElement;
  let width = $state(1000);

  function clearSearch() {
    vaultStore.setSearchQuery('');
    field.focus();
  }
</script>

<svelte:window bind:innerWidth={width} />

<div class="flex items-center gap-2 border-b px-3 py-2 text-muted-foreground sm:gap-4 sm:px-5">
  <div class="search flex min-w-0 flex-1 items-center gap-2 sm:gap-3">
    <Search class="size-[18px] shrink-0" />
    <input
      bind:this={field}
      type="text"
      aria-label="Search keys"
      placeholder={width < 640 ? 'Search keys' : 'Search keys, apps or descriptions'}
      title="Search by key name, app or description"
      value={$vaultStore.searchQuery}
      oninput={(event) => vaultStore.setSearchQuery(event.currentTarget.value)}
      onkeydown={(event) => event.key === 'Escape' && clearSearch()}
      class="h-10 min-w-0 flex-1 text-ellipsis text-sm text-foreground outline-none placeholder:text-muted-foreground"
    />
    {#if $vaultStore.searchQuery}
      <span class="hidden text-xs tabular-nums sm:block" role="status">
        {$filteredKeys.length} of {$vaultStore.keys.length}
      </span>
      <button class="rounded-md p-2 hover:bg-muted" onclick={clearSearch} aria-label="Clear search" title="Clear search">
        <X class="size-4" />
      </button>
    {/if}
  </div>
  <div class="view-switch flex shrink-0 rounded-lg border bg-muted p-0.5" role="group" aria-label="Key view">
    <button aria-pressed={!grouped} aria-label="List" title="List" onclick={() => setGrouped(false)}>
      <List class="size-4" /><span class="hidden sm:inline">List</span>
    </button>
    <button aria-pressed={grouped} aria-label="By app" title="Group by app" onclick={() => setGrouped(true)}>
      <Folder class="size-4" /><span class="hidden sm:inline">By app</span>
    </button>
  </div>
</div>

<style>
  .search:focus-within { box-shadow: inset 0 -2px var(--primary); color: var(--primary); }
  .view-switch button {
    display: flex;
    gap: 6px;
    align-items: center;
    padding: 7px 10px;
    border-radius: 6px;
    font-size: 13px;
    font-weight: 600;
  }
  .view-switch button:hover { color: var(--foreground); }
  .view-switch button[aria-pressed="true"] {
    background: var(--card);
    color: var(--primary);
    box-shadow: 0 1px 4px #201d4720;
  }
</style>
