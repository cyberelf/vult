<script lang="ts">
  import { filteredKeys, vaultStore } from '$lib/stores/vault';
  import KeyActions from './KeyActions.svelte';
  import KeyDetails from './KeyDetails.svelte';
  import EditableCell from './EditableCell.svelte';

  import type { ApiKey } from '$lib/types';
  import { ChevronRight, Folder, FolderOpen, KeyRound } from 'lucide-svelte';
  import { SvelteSet } from 'svelte/reactivity';

  let { grouped }: { grouped: boolean } = $props();
  let expandedKeyId = $state<ApiKey['id'] | null>(null);
  const collapsed = new SvelteSet<string>();

  const groups = $derived.by(() => {
    if (!grouped) return [];
    const byApp = new Map<string, ApiKey[]>();
    for (const key of $filteredKeys) {
      const app = key.appName ?? key.app_name ?? '';
      const entries = byApp.get(app);
      if (entries) entries.push(key);
      else byApp.set(app, [key]);
    }
    return [...byApp].sort(([a], [b]) =>
      a && b ? a.localeCompare(b, undefined, { numeric: true }) : Number(!a) - Number(!b)
    );
  });

  // A search should surface matches even when their group was collapsed.
  $effect(() => {
    if ($vaultStore.searchQuery) collapsed.clear();
  });

  function toggleGroup(app: string, keys: ApiKey[]) {
    if (collapsed.delete(app)) return;
    collapsed.add(app);
    if (keys.some(key => key.id === expandedKeyId)) expandedKeyId = null;
  }
</script>

{#snippet entries(keys: ApiKey[])}
  <ul class="divide-y divide-border">
    {#each keys as key (key.id)}
      {@const expanded = expandedKeyId === key.id}
      <li>
        <div class="columns entry" class:expanded>
          <div class="flex items-center gap-3">
            {#if grouped}
              <KeyRound class="ml-1 size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
            {:else}
              <div aria-hidden="true" class="initial">
                {(key.appName || key.keyName || '#').match(/^./u)?.[0].toUpperCase()}
              </div>
            {/if}
            <div class="min-w-0 flex-1">
              <EditableCell value={key.keyName} label="Key Name" class="font-semibold text-foreground"
                onSave={(keyName) => vaultStore.saveKey({ id: key.id, keyName })} />
              {#if !grouped}
                <EditableCell value={key.appName || ''} label="App Name" placeholder="No app" class="text-xs"
                  onSave={(appName) => vaultStore.saveKey({ id: key.id, appName })} />
              {/if}
            </div>
          </div>
          <div class="mask" aria-label="Masked API key">••••••••</div>
          <div class="url">
            <span class="field-label">API URL</span>
            <EditableCell value={key.apiUrl || ''} label="API URL" placeholder="—"
              onSave={(apiUrl) => vaultStore.saveKey({ id: key.id, apiUrl })} />
          </div>
          <div class="description">
            <span class="field-label">Description</span>
            <EditableCell value={key.description || ''} label="Description" placeholder="—"
              onSave={(description) => vaultStore.saveKey({ id: key.id, description })} />
          </div>
          <div class="actions">
            <KeyActions {key} {expanded} onToggleExpand={() => expandedKeyId = expanded ? null : key.id} />
          </div>
        </div>
        {#if expanded}
          {#key key}
            <KeyDetails {key} {grouped} />
          {/key}
        {/if}
      </li>
    {/each}
  </ul>
{/snippet}

<div class="keys">
  <div class="columns headings" aria-hidden="true">
    <span>{grouped ? 'Key name' : 'Key / App'}</span>
    <span>API Key</span>
    <span>API URL</span>
    <span>Description</span>
    <span class="text-right">Actions</span>
  </div>
  {#if grouped}
    {#each groups as [app, keys] (app)}
      {@const open = !collapsed.has(app)}
      <section class="border-b last:border-0">
        <h2>
          <button class="group-heading" aria-expanded={open} onclick={() => toggleGroup(app, keys)}>
            <ChevronRight class={open ? 'size-4 shrink-0 rotate-90' : 'size-4 shrink-0'} />
            {#if open}
              <FolderOpen class="size-[18px] shrink-0 text-primary" />
            {:else}
              <Folder class="size-[18px] shrink-0 text-primary" />
            {/if}
            <span class="min-w-0 truncate text-foreground" class:italic={!app} title={app || 'No app'}>{app || 'No app'}</span>
            <span class="rounded-full bg-accent px-2 text-xs leading-5 tabular-nums text-accent-foreground">{keys.length}</span>
          </button>
        </h2>
        {#if open}
          {@render entries(keys)}
        {/if}
      </section>
    {/each}
  {:else}
    {@render entries($filteredKeys)}
  {/if}
</div>

<style>
  .group-heading {
    display: flex;
    width: 100%;
    gap: 9px;
    align-items: center;
    padding: 11px 16px;
    font-weight: 600;
    background: color-mix(in srgb, var(--accent) 34%, var(--card));
  }
  .group-heading:hover { background: var(--accent); }
  .group-heading:focus-visible { outline-offset: -2px; }
  .keys { container-type: inline-size; font-size: 14px; color: var(--muted-foreground); }
  .columns {
    display: grid;
    grid-template-columns: 1.2fr 94px 1.1fr 1fr 134px;
    align-items: center;
    gap: 12px;
    padding: 10px 20px;
  }
  .columns > div { min-width: 0; }
  .headings, .field-label { font-size: 11px; text-transform: uppercase; font-weight: 600; letter-spacing: .07em; }
  .headings { background: var(--background); border-bottom: 1px solid var(--border); }
  .entry:hover, .expanded { background: color-mix(in srgb, var(--accent) 28%, transparent); }
  .initial {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    background: var(--accent);
    border-radius: 11px;
    font-weight: 650;
    color: var(--accent-foreground);
  }
  .mask { font: 15px monospace; letter-spacing: 1px; }
  .url { font-size: 13px; }
  .field-label { display: none; }
  @container (max-width: 750px) {
    .columns { grid-template-columns: 1fr 1fr; padding: 16px; gap: 8px 16px; }
    .headings { display: none; }
    .mask { grid-area: 2 / 1; }
    .actions { grid-area: 1 / 2; }
    .field-label { display: block; }
  }
  @container (max-width: 440px) {
    .columns { grid-template-columns: 1fr 140px; }
    .entry > div:first-child, .url, .description { grid-column: 1 / -1; }
    .actions { grid-area: 2 / 2; }
  }
</style>
