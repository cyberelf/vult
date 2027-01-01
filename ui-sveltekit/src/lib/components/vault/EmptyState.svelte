<script lang="ts">
  import { vaultStore } from '$lib/stores/vault';
  import { KeyRound, SearchX } from 'lucide-svelte';
</script>

<div class="flex flex-col items-center px-5 py-16 text-center sm:py-24">
  <div class="mb-5 grid size-14 place-items-center rounded-2xl bg-accent text-accent-foreground">
    {#if $vaultStore.searchQuery}
      <SearchX class="size-7" />
    {:else}
      <KeyRound class="size-7" />
    {/if}
  </div>
  <h2 class="text-lg font-semibold">{$vaultStore.searchQuery ? 'No matching keys' : 'No API keys yet'}</h2>
  <p class="mt-1 text-sm text-muted-foreground">
    {$vaultStore.searchQuery ? 'Try a different app, key name or description.' : 'Select Add Key to store your first API key.'}
  </p>
</div>
