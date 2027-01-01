<script lang="ts">
  import type { ApiKey } from '$lib/types';
  import EditableCell from './EditableCell.svelte';
  import { vaultStore } from '$lib/stores/vault';
  import { revealApiKey } from '$lib/services/tauri';
  import { Eye, EyeOff } from 'lucide-svelte';
  import { onDestroy } from 'svelte';

  let { key, grouped }: { key: ApiKey; grouped: boolean } = $props();
  let secret = $state('');
  let pending = $state(false);
  let failed = $state(false);
  let closed = false;

  onDestroy(() => {
    closed = true;
    secret = '';
  });

  async function toggleReveal() {
    if (secret) {
      secret = '';
      return;
    }
    pending = true;
    failed = false;
    try {
      const value = await revealApiKey(key.id);
      if (!closed) secret = value;
    } catch {
      failed = true;
    } finally {
      pending = false;
    }
  }
</script>

<div class="grid gap-4 border-t bg-background p-5 text-sm sm:grid-cols-2 sm:gap-7">
  <div class="min-w-0">
    <div class="mb-2 font-medium text-foreground">Full API key</div>
    <div class="flex items-center gap-2 rounded-lg border bg-card px-3 py-1">
      <code class="min-w-0 flex-1 select-all break-all text-foreground">{secret || '••••••••••••••••'}</code>
      <button class="rounded-md p-2 text-primary hover:bg-accent" disabled={pending} onclick={toggleReveal}
        aria-label={secret ? 'Hide key' : 'Reveal key'} title={secret ? 'Hide key' : 'Reveal key'}>
        {#if secret}<EyeOff class="size-4" />{:else}<Eye class="size-4" />{/if}
      </button>
    </div>
    {#if failed}<p role="alert" class="mt-1 text-destructive">Could not reveal this key. Try again.</p>{/if}
    <div class="mt-3 space-y-1 text-xs">
      {#if key.createdAt}<p>Created {new Date(key.createdAt).toLocaleString()}</p>{/if}
      {#if key.updatedAt}<p>Updated {new Date(key.updatedAt).toLocaleString()}</p>{/if}
    </div>
  </div>
  <dl class="min-w-0">
    {#if grouped}
      <dt class="font-medium text-foreground">App name</dt>
      <dd class="mb-3">
        <EditableCell value={key.appName || ''} label="App Name" placeholder="No app"
          onSave={(appName) => vaultStore.saveKey({ id: key.id, appName })} />
      </dd>
    {/if}
    <dt class="font-medium text-foreground">API URL</dt>
    <dd class="mt-1 break-all">{key.apiUrl || '—'}</dd>
    <dt class="mt-3 font-medium text-foreground">Description</dt>
    <dd class="mt-1 whitespace-pre-wrap break-words">{key.description || '—'}</dd>
  </dl>
</div>
