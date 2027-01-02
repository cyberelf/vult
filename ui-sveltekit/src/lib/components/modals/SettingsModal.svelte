<script lang="ts">
  import { Dialog } from '$lib/components/ui/shadcn/dialog';
  import { Button } from '$lib/components/ui/shadcn/button';
  import { Fingerprint, Download } from 'lucide-svelte';
  import { Label } from '$lib/components/ui/shadcn/label';
  import { vaultStore } from '$lib/stores/vault';
  import { updates } from '$lib/stores/updates';

  interface Props {
    open: boolean;
    onClose: () => void;
  }

  let { open = $bindable(false), onClose }: Props = $props();

  async function checkForUpdates() {
    await updates.check();
    if (open) updates.review();
  }

  const biometricAvailable = $derived(
    $vaultStore.biometricAvailability === 'available'
  );

  async function handleToggleBiometric() {
    await vaultStore.toggleBiometric(!$vaultStore.biometricEnabled);
  }

  function getBiometricStatusText(): string {
    switch ($vaultStore.biometricAvailability) {
      case 'available':
        return 'Windows Hello is available';
      case 'not_configured':
        return 'Windows Hello is not configured';
      case 'device_not_present':
        return 'No biometric device found';
      case 'not_supported':
        return 'Not supported on this system';
      default:
        return 'Checking availability...';
    }
  }
</script>

{#if open}
  <Dialog title="Settings" {onClose} dismissOnBackdrop>
    <div class="space-y-5">
      <!-- Biometric Settings Section -->
      <div class="space-y-4">
        <div class="space-y-2">
          <h3 class="flex items-center gap-2 font-semibold">
            <Fingerprint class="size-5 text-primary" /> Windows Hello
          </h3>
          <p class="text-sm text-muted-foreground">
            {getBiometricStatusText()}
          </p>
        </div>

        {#if biometricAvailable}
          <div class="flex items-center justify-between p-4 bg-muted/50 rounded-lg">
            <div class="space-y-1 flex-1 pr-3">
              <Label className="text-sm font-medium">Enable Windows Hello</Label>
              <p class="text-xs text-muted-foreground">
                Use biometric authentication to unlock the vault
              </p>
            </div>
            <button
              onclick={handleToggleBiometric}
              class={`relative inline-flex h-6 w-11 shrink-0 items-center rounded-full transition-colors ${
                $vaultStore.biometricEnabled
                  ? 'bg-primary'
                  : 'bg-muted-foreground/20'
              }`}
              role="switch"
              aria-checked={$vaultStore.biometricEnabled}
              aria-label="Toggle Windows Hello biometric authentication"
            >
              <span
                class={`inline-block h-4 w-4 transform rounded-full bg-white transition-transform ${
                  $vaultStore.biometricEnabled ? 'translate-x-6' : 'translate-x-1'
                }`}
              ></span>
            </button>
          </div>

          {#if $vaultStore.biometricEnabled}
            <div class="p-3 bg-primary/10 border border-primary/20 rounded-md">
              <p class="text-xs text-primary">
                Windows Hello is enabled. You can unlock using biometric authentication or PIN.
              </p>
            </div>
          {/if}
        {:else}
          <div class="p-3 bg-muted/50 rounded-md">
            <p class="text-xs text-muted-foreground">
              {#if $vaultStore.biometricAvailability === 'not_configured'}
                Please configure Windows Hello in Windows Settings to use biometric unlock.
              {:else if $vaultStore.biometricAvailability === 'device_not_present'}
                No biometric device detected on this system.
              {:else}
                Windows Hello biometric unlock is only available on Windows 10 (1903+) and Windows 11.
              {/if}
            </p>
          </div>
        {/if}
      </div>

      <section class="space-y-3 border-t pt-4" aria-labelledby="updates-heading">
        <div class="flex items-center justify-between">
          <h3 id="updates-heading" class="flex items-center gap-2 font-semibold">
            <Download class="size-5 text-primary" /> Software updates
          </h3>
          <span class="text-sm text-muted-foreground">v{__APP_VERSION__}</span>
        </div>
        <label class="flex items-center gap-2 text-sm">
          <input class="size-4" type="checkbox" checked={$updates.automatic}
            onchange={(event) => updates.setAutomatic(event.currentTarget.checked)} />
          Check GitHub Releases at startup and every 6 hours
        </label>
        <div class="text-sm text-muted-foreground" role="status">
          {#if $updates.error}
            <p class="text-red-700 dark:text-red-300">{$updates.error}</p>
          {:else if $updates.status === 'current'}
            Vult is up to date.
          {:else if $updates.offer}
            Vult v{$updates.offer.version} is available.
          {:else}
            Vult will ask before downloading and installing an update.
          {/if}
        </div>
        <div class="flex flex-wrap gap-2">
          <Button size="sm" variant="secondary" onclick={checkForUpdates}
            disabled={$updates.status === 'checking' || $updates.status === 'installing'}>
            {$updates.status === 'checking' ? 'Checking…' : 'Check for updates'}
          </Button>
          {#if $updates.status === 'available'}
            <Button size="sm" variant="primary" onclick={updates.review}>Review update</Button>
          {/if}
        </div>
      </section>

      <!-- Actions -->
      <div class="flex justify-end gap-3 pt-4 border-t">
        <Button variant="secondary" onclick={onClose}>
          Close
        </Button>
      </div>
    </div>
  </Dialog>
{/if}
