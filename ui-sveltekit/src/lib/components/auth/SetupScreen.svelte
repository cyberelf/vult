<script lang="ts">
  import { TriangleAlert } from 'lucide-svelte';
  import { error, vaultStore } from '$lib/stores/vault';
  import { Button } from '$lib/components/ui/shadcn/button';
  import { Input } from '$lib/components/ui/shadcn/input';
  import { Label } from '$lib/components/ui/shadcn/label';

  let pin = $state('');
  let pinConfirm = $state('');
  let processing = $state(false);

  async function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    if (processing) return;

    // Client-side validation
    if (pin.length < 6) {
      return;
    }
    if (pin !== pinConfirm) {
      return;
    }

    processing = true;
    await vaultStore.setupVault(pin, pinConfirm);
    processing = false;
  }

  function getErrorMessage(): string | null {
    if (pin.length < 6 && pin.length > 0) {
      return 'PIN must be at least 6 characters';
    }
    if (pinConfirm && pin !== pinConfirm) {
      return 'PINs do not match';
    }
    return null;
  }
</script>

<h1 class="text-[27px] font-semibold tracking-tight">Create your vault</h1>
<p class="mb-5 mt-1 text-sm text-muted-foreground">Choose a PIN to protect your API keys.</p>

<form onsubmit={handleSubmit} class="space-y-4">
  <div class="space-y-2">
    <Label htmlFor="pin">PIN</Label>
    <Input
      id="pin"
      type="password"
      bind:value={pin}
      placeholder="At least 6 characters"
      minlength={6}
      required
      disabled={processing}
      autocomplete="new-password"
    />
  </div>

  <div class="space-y-2">
    <Label htmlFor="pin-confirm">Confirm PIN</Label>
    <Input
      id="pin-confirm"
      type="password"
      bind:value={pinConfirm}
      placeholder="Confirm your PIN"
      minlength={6}
      required
      disabled={processing}
      autocomplete="new-password"
    />
  </div>

  {#if getErrorMessage()}
    <p class="text-sm text-destructive">{getErrorMessage()}</p>
  {/if}

  {#if $error}
    <div class="p-3 bg-destructive/10 border border-destructive/20 rounded-md">
      <p class="text-sm text-destructive">{$error}</p>
    </div>
  {/if}

  <Button
    type="submit"
    variant="primary"
    class="mt-2 w-full"
    disabled={processing || pin.length < 6 || pin !== pinConfirm}
  >
    {processing ? 'Creating Vault...' : 'Create Vault'}
  </Button>
</form>

<p class="mt-5 flex gap-2 text-xs leading-5 text-muted-foreground">
  <TriangleAlert class="mt-0.5 size-4 shrink-0 text-amber-600 dark:text-amber-400" />
  If you forget this PIN, you’ll lose access to your keys. There’s no recovery option.
</p>
