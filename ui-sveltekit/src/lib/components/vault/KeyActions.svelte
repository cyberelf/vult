<script lang="ts">
  import type { ApiKey } from '$lib/types';
  import { uiStore } from '$lib/stores/ui';
  import { ChevronDown, Copy, Pencil, Trash2 } from 'lucide-svelte';
  import { copyApiKeyById } from '$lib/services/tauri';

  let { key, expanded, onToggleExpand }: {
    key: ApiKey;
    expanded: boolean;
    onToggleExpand: () => void;
  } = $props();

  async function copy() {
    try {
      await copyApiKeyById(key.id);
      uiStore.showToast('API key copied', 'success');
    } catch {
      uiStore.showToast('Could not copy the API key.', 'error');
    }
  }
</script>

<div class="flex items-center justify-end gap-0.5 text-muted-foreground">
  <button onclick={copy} aria-label="Copy key" title="Copy key"><Copy /></button>
  <button onclick={() => uiStore.openModal('key', key.id)} aria-label="Edit key" title="Edit key"><Pencil /></button>
  <button onclick={() => uiStore.openModal('delete', key.id)} aria-label="Delete key" title="Delete key" class="delete"><Trash2 /></button>
  <button onclick={onToggleExpand} aria-expanded={expanded} aria-label="View key details" title={expanded ? 'Hide details' : 'View details'}>
    <ChevronDown class={expanded ? 'rotate-180' : ''} />
  </button>
</div>

<style>
  button { padding: 8px; border-radius: 8px; }
  button:hover, button[aria-expanded="true"] { background: var(--accent); color: var(--accent-foreground); }
  .delete:hover { background: color-mix(in srgb, var(--danger) 10%, transparent); color: var(--danger); }
  button :global(svg) { width: 16px; height: 16px; }
</style>
