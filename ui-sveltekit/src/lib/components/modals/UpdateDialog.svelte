<script lang="ts">
  import { updates } from '$lib/stores/updates';
  import { Button } from '$lib/components/ui/shadcn/button';
  import { currentScreen } from '$lib/stores/vault';

  let dialog: HTMLDialogElement;
  $effect(() => {
    if ($updates.dialog) {
      if ($currentScreen !== 'vault' && $updates.status === 'available') {
        updates.dismiss();
      } else if (!dialog.open) {
        dialog.showModal();
      }
    } else {
      dialog.close();
    }
  });
</script>

<dialog bind:this={dialog} aria-labelledby="update-title"
  oncancel={(event) => { event.preventDefault(); updates.dismiss(); }}
  class="m-auto w-[min(92vw,30rem)] rounded-2xl border bg-card p-6 text-foreground shadow-2xl backdrop:bg-slate-950/45 backdrop:backdrop-blur-[3px]">
  <h2 class="text-xl font-semibold" id="update-title">
    {$updates.offer ? `Update to Vult v${$updates.offer.version}` : 'Software update'}
  </h2>
  {#if $updates.status === 'installing'}
    <p role="status" class="mt-4 text-sm">Downloading and verifying the update. Vult will lock and restart.</p>
    <progress class="mt-4 w-full" aria-label="Installing update"></progress>
  {:else if $updates.offer}
    <p class="mt-1 text-sm text-muted-foreground">Installed version · v{__APP_VERSION__}</p>
    {#if $updates.offer.notes}
      <div class="my-4 max-h-[35vh] overflow-auto whitespace-pre-wrap break-words rounded-md bg-muted/50 p-3 text-sm">{$updates.offer.notes}</div>
    {/if}
    <p class="my-4 text-sm">Vult will download the update from GitHub, verify its signature, lock your vault and restart.</p>
    <div class="flex flex-wrap justify-end gap-2">
      <Button variant="secondary" onclick={updates.dismiss}>Later</Button>
      <Button variant="primary" onclick={updates.install}>Install and restart</Button>
    </div>
  {:else}
    <p role="alert" class="my-4 text-sm">{$updates.error}</p>
    <div class="flex flex-wrap justify-end gap-2">
      <Button variant="secondary" onclick={updates.dismiss}>Close</Button>
      {#if $currentScreen === 'vault'}
        <Button variant="primary" onclick={updates.check} disabled={$updates.status === 'checking'}>
          {$updates.status === 'checking' ? 'Checking…' : 'Check again'}
        </Button>
      {/if}
    </div>
  {/if}
</dialog>
