<script lang="ts">
  import type { Snippet } from 'svelte';
  import mark from '$lib/assets/vult.png';
  import ThemeToggle from './ThemeToggle.svelte';

  let { children }: { children?: Snippet } = $props();
</script>

<header class="border-b border-border bg-card">
  <div class="page-width flex min-h-16 items-center justify-between gap-2 sm:min-h-[72px]">
    <div class="flex shrink-0 items-center gap-1.5 sm:gap-2">
      <img src={mark} alt="" width="36" height="36" class="size-7 sm:size-9" />
      <span class="text-xl font-bold tracking-tight sm:text-2xl">Vult</span>
      <span class="rounded-md border border-border bg-muted px-1.5 py-0.5 font-mono text-xs text-muted-foreground sm:ml-1 sm:px-2">v{__APP_VERSION__}</span>
    </div>
    <div class="flex items-center gap-1 sm:gap-2">
      <ThemeToggle />
      {@render children?.()}
    </div>
  </div>
</header>
