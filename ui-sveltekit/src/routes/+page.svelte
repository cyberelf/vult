<script lang="ts">
  import SetupScreen from '$lib/components/auth/SetupScreen.svelte';
  import UnlockScreen from '$lib/components/auth/UnlockScreen.svelte';
  import VaultScreen from '$lib/components/vault/VaultScreen.svelte';
  import AppHeader from '$lib/components/ui/AppHeader.svelte';
  import safe from '$lib/assets/safe.png';
  import { currentScreen, isLoading } from '$lib/stores/vault';
  import { updates } from '$lib/stores/updates';
</script>

{#if $currentScreen === 'vault'}
  <VaultScreen />
{:else}
  <div class="flex min-h-screen flex-col">
    <AppHeader />
    <main class="grid flex-1 place-items-center p-4 sm:p-8">
      <div class="auth-panel">
        <div class="introduction">
          <img src={safe} alt="" width="232" height="232" class="mb-6 w-full max-w-[232px] drop-shadow-[0_14px_10px_rgba(45,26,118,0.18)]" />
          <h2 class="text-xl font-semibold tracking-tight">Your private API key vault</h2>
          <p class="mt-2 max-w-[290px] text-sm leading-relaxed text-muted-foreground">
            Keep API keys encrypted on this device. Find and copy them by app or key name.
          </p>
        </div>
        <div class="flex flex-col justify-center p-6 sm:p-10 lg:p-12">
          {#if $currentScreen === 'setup'}
            <SetupScreen />
          {:else}
            <UnlockScreen />
          {/if}
          {#if $updates.status === 'available' && !$updates.dismissed}
            <p role="status" class="mt-5 rounded-lg bg-accent px-3 py-2 text-center text-sm text-accent-foreground">
              Vult v{$updates.offer?.version} is available.
              {$currentScreen === 'setup' ? 'Finish setup' : 'Unlock'} to review the update.
            </p>
          {/if}
        </div>
      </div>
    </main>
  </div>
{/if}

{#if $isLoading}
  <div class="fixed inset-0 z-50 grid place-items-center bg-background/80 backdrop-blur-sm" role="status" aria-label="Loading">
    <div class="size-9 animate-spin rounded-full border-[3px] border-primary border-t-transparent"></div>
  </div>
{/if}

<style>
  .auth-panel {
    display: grid;
    grid-template-columns: 46% 1fr;
    width: min(100%, 880px);
    min-height: 460px;
    overflow: hidden;
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 24px;
    box-shadow: 0 18px 60px -24px #21165230, 0 2px 5px #21165205;
  }

  .introduction {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 32px 24px 48px;
    text-align: center;
    background: radial-gradient(ellipse at 50% 38%, var(--card), transparent 70%), var(--accent);
  }

  @media (max-width: 739px) {
    .auth-panel { grid-template-columns: 1fr; max-width: 460px; min-height: 0; }
    .introduction { padding: 24px 16px; }
    .introduction img { display: none; }
  }
</style>
