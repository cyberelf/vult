<script lang="ts">
  import { Dialog } from '$lib/components/ui/shadcn/dialog';
  import { uiStore } from '$lib/stores/ui';
  import { vaultStore } from '$lib/stores/vault';
  import * as tauri from '$lib/services/tauri';
  import { Button } from '$lib/components/ui/shadcn/button';
  import type { ApiKey } from '$lib/types';

  interface Props {
    open: boolean;
    keyData: ApiKey;
  }

  let { open, keyData }: Props = $props();
  let processing = $state(false);

  async function handleConfirm() {
    if (processing) return;

    processing = true;

    try {
      await tauri.deleteApiKey(keyData.id);
      vaultStore.removeKey(keyData.id);
      uiStore.showToast('API key deleted successfully', 'success');
      uiStore.closeModal();
    } catch (err) {
      uiStore.showToast(
        err instanceof Error ? err.message : 'Failed to delete key',
        'error'
      );
    } finally {
      processing = false;
    }
  }
</script>

{#if open}
  <Dialog title="Delete API key?" onClose={uiStore.closeModal} busy={processing}>
    <p class="text-sm text-muted-foreground">This permanently removes the key from your vault.</p>
    <div class="my-5 space-y-1 rounded-lg bg-muted p-4 text-sm break-all">
      <p class="font-semibold">{keyData.keyName}</p>
      <p class="text-muted-foreground">{keyData.appName || 'No app'}</p>
    </div>
    <div class="flex justify-end gap-3">
      <Button variant="secondary" onclick={uiStore.closeModal} disabled={processing}>Cancel</Button>
      <Button variant="danger" onclick={handleConfirm} disabled={processing}>
        {processing ? 'Deleting...' : 'Delete'}
      </Button>
    </div>
  </Dialog>
{/if}
