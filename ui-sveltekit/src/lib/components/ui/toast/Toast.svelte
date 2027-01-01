<script lang="ts">
  import { uiStore } from '$lib/stores/ui';
  import { fade } from 'svelte/transition';
  import { CircleCheck, AlertCircle, Info } from 'lucide-svelte';
  import { onMount } from 'svelte';

  let visible = false;
  let toastMessage = '';
  let toastType: 'success' | 'error' | 'info' = 'info';

  onMount(() => {
    const unsub = uiStore.subscribe((state) => {
      if (state.toast) {
        toastMessage = state.toast;
        toastType = state.toastType;
        visible = true;
      } else {
        visible = false;
      }
    });
    return unsub;
  });

  const iconMap = {
    success: CircleCheck,
    error: AlertCircle,
    info: Info,
  };
</script>

{#if visible}
  <div
    class="fixed bottom-4 right-4 z-[100] flex items-center gap-3 px-4 py-3 rounded-lg shadow-lg max-w-[min(500px,90vw)] border bg-card text-foreground"
    role="status"
    transition:fade={{ duration: 200 }}
  >
    <svelte:component this={iconMap[toastType]} class={toastType === 'error' ? 'size-5 shrink-0 text-danger' : 'size-5 shrink-0 text-primary'} />
    <span class="flex-1 text-sm font-medium">{toastMessage}</span>
  </div>
{/if}
