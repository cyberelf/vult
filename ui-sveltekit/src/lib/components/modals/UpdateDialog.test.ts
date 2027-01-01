import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { writable } from 'svelte/store';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { updates } from '$lib/stores/updates';
import SettingsModal from './SettingsModal.svelte';
import UpdateDialog from './UpdateDialog.svelte';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
vi.mock('$lib/stores/vault', () => ({
  currentScreen: writable('vault'),
  vaultStore: writable({ biometricAvailability: 'not_supported' }),
}));

describe('Settings updates', () => {
  beforeEach(() => {
    vi.stubGlobal('__APP_VERSION__', '0.2.6');
    Object.defineProperties(HTMLDialogElement.prototype, {
      showModal: { configurable: true, value(this: HTMLDialogElement) { this.open = true; } },
      close: { configurable: true, value(this: HTMLDialogElement) { this.open = false; } },
    });
  });
  afterEach(() => {
    vi.unstubAllGlobals();
    vi.mocked(invoke).mockReset();
    updates.dismiss();
  });

  it('renders notes as text and asks before installation, then recovers from a failed verification', async () => {
    vi.mocked(invoke).mockResolvedValueOnce({
      success: true, data: { version: '1.0.0', notes: '<strong>Untrusted notes</strong>' },
    }).mockRejectedValueOnce('Signature verification failed');
    render(SettingsModal, { open: true, onClose: vi.fn() });
    render(UpdateDialog);
    await fireEvent.click(screen.getByRole('button', { name: 'Check for updates' }));
    await fireEvent.click(await screen.findByRole('button', { name: 'Review update' }));
    expect(screen.getByText('<strong>Untrusted notes</strong>').children.length).toBe(0);
    await fireEvent.click(screen.getByRole('button', { name: 'Later' }));
    expect(invoke).toHaveBeenCalledOnce();
    await fireEvent.click(screen.getByRole('button', { name: 'Review update' }));
    await fireEvent.click(screen.getByRole('button', { name: 'Install and restart' }));
    await waitFor(() => expect(screen.getByRole('alert').textContent).toBe('Signature verification failed'));
    expect(invoke).toHaveBeenLastCalledWith('install_app_update', { version: '1.0.0' });
  });
});
