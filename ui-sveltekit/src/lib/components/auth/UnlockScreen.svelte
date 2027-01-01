<script lang="ts">
  import { vaultStore } from '$lib/stores/vault';
  import { Button } from '$lib/components/ui/shadcn/button';
  import { Input } from '$lib/components/ui/shadcn/input';
  import { Label } from '$lib/components/ui/shadcn/label';
  import { Fingerprint, LockKeyholeOpen, Timer } from 'lucide-svelte';
  import { error, isLoading } from '$lib/stores/vault';

  let pin = $state('');
  let processing = $state(false);
  let showPinInput = $state(false); // Start with Windows Hello if available

  // Determine if Windows Hello should be shown as default
  const biometricAvailable = $derived(
    $vaultStore.biometricAvailability === 'available' &&
    $vaultStore.biometricEnabled
  );

  const biometricReady = $derived(
    biometricAvailable && $vaultStore.biometricStorageEnabled
  );

  // Show Windows Hello by default if ready, otherwise show PIN
  $effect(() => {
    if (!biometricAvailable || !$vaultStore.biometricStorageEnabled) {
      showPinInput = true;
    } else {
      showPinInput = false;
    }
  });

  async function handleSubmit(event: Event) {
    event.preventDefault();
    if (processing) return;
    processing = true;
    await vaultStore.unlock(pin);
    processing = false;
  }

  async function handleBiometricUnlock() {
    if (processing) return; // Prevent double-click
    processing = true;
    try {
      await vaultStore.unlockWithBiometric();
    } catch (err) {
      // Biometric failed - show PIN input for fallback
      showPinInput = true;
    } finally {
      processing = false; // Always reset processing state
    }
  }

  function showPinFallback() {
    showPinInput = true;
  }
</script>

<h1 class="text-[27px] font-semibold tracking-tight">Unlock your vault</h1>
<p class="mb-6 mt-1 text-sm text-muted-foreground">
  {#if biometricReady && !showPinInput}
    Verify your identity with Windows Hello.
  {:else if biometricAvailable && !$vaultStore.biometricStorageEnabled}
    Enter your PIN to enable Windows Hello.
  {:else}
    Enter your PIN to access your API keys.
  {/if}
</p>

{#if $error}
  <div class="p-3 bg-destructive/10 border border-destructive/20 rounded-md mb-6">
    <p class="text-sm text-destructive">{$error}</p>
  </div>
{/if}

{#if biometricReady && !showPinInput}
  <!-- Windows Hello unlock (default when available) -->
  <div class="space-y-4">
    <Button
      onclick={handleBiometricUnlock}
      variant="primary"
      class="w-full"
      disabled={processing || $isLoading}
    >
      <Fingerprint class="size-5" />
      <span>{processing || $isLoading ? 'Unlocking...' : 'Unlock with Windows Hello'}</span>
    </Button>

    <Button
      onclick={showPinFallback}
      variant="secondary"
      class="w-full"
      disabled={processing || $isLoading}
    >
      Use PIN instead
    </Button>
  </div>
{:else}
  <!-- PIN unlock form -->
  <form onsubmit={handleSubmit} class="space-y-5">
    <div class="space-y-2">
      <Label htmlFor="unlock-pin">PIN</Label>
      <Input
        id="unlock-pin"
        type="password"
        bind:value={pin}
        placeholder="Enter your PIN"
        required
        disabled={processing || $isLoading}
        autocomplete="current-password"
        autofocus
      />
    </div>

    <Button
      type="submit"
      variant="primary"
      class="w-full"
      disabled={processing || $isLoading || pin.length < 6}
    >
      <LockKeyholeOpen class="size-4" />
      <span>{processing || $isLoading ? 'Unlocking...' : 'Unlock'}</span>
    </Button>

    {#if biometricReady}
      <Button
        onclick={() => showPinInput = false}
        type="button"
        variant="secondary"
        class="w-full"
        disabled={processing || $isLoading}
      >
        Use Windows Hello instead
      </Button>
    {/if}
  </form>
{/if}

<p class="mt-6 flex items-center justify-center gap-2 text-xs text-muted-foreground">
  <Timer class="size-4 shrink-0" /> Auto-locks after 5 minutes of inactivity
</p>
