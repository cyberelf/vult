<script lang="ts">
  import type { Snippet } from 'svelte';
  import { onMount } from 'svelte';
  import { X } from 'lucide-svelte';

  let { title, children, onClose, busy = false, dismissOnBackdrop = false }: {
    title: string;
    children: Snippet;
    onClose: () => void;
    busy?: boolean;
    dismissOnBackdrop?: boolean;
  } = $props();

  let dialog: HTMLDialogElement;
  onMount(() => {
    const element = dialog;
    element.showModal();
    element.querySelector<HTMLInputElement>('form input:not(:disabled)')?.focus({ preventScroll: true });
    return () => element.close();
  });
</script>

<dialog
  bind:this={dialog}
  aria-label={title}
  oncancel={(event) => {
    event.preventDefault();
    if (!busy) onClose();
  }}
  onpointerdown={(event) => {
    if (dismissOnBackdrop && event.target === dialog && !busy) onClose();
  }}
  class="m-auto max-h-[92dvh] w-[min(92vw,510px)] max-w-none overflow-y-auto rounded-2xl border bg-card text-foreground shadow-2xl backdrop:bg-slate-950/45 backdrop:backdrop-blur-[3px]"
>
  <div class="px-5 pb-5 sm:px-6 sm:pb-6">
    <header class="mb-5 flex items-center justify-between gap-3 border-b py-4">
      <h2 class="break-words text-xl font-semibold tracking-tight">{title}</h2>
      <button type="button" class="rounded-lg p-2 text-muted-foreground hover:bg-muted" onclick={onClose} disabled={busy} aria-label="Close modal">
        <X class="size-[18px]" />
      </button>
    </header>
    {@render children()}
  </div>
</dialog>
