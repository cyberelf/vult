import { fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { themeStore } from '$lib/stores/theme';
import { invoke } from '@tauri-apps/api/core';
import { vaultStore } from '$lib/stores/vault';
import { uiStore } from '$lib/stores/ui';
import { updates } from '$lib/stores/updates';
import UpdateDialog from '$lib/components/modals/UpdateDialog.svelte';
import Page from './+page.svelte';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

const ipc = vi.mocked(invoke);

async function openVault(apps: (string | null)[] = ['Alpha', 'Beta']) {
  ipc.mockResolvedValueOnce(undefined).mockResolvedValueOnce({
    success: true,
    data: apps.map((app_name, id) => ({
      id: String(id + 1), app_name, key_name: id < 2 ? 'Access token' : 'Token ' + id,
    })),
  });
  await vaultStore.unlock('sample');
  ipc.mockClear();
  render(Page);
}

describe('desktop interface', () => {
  beforeEach(() => {
    vi.stubGlobal('__APP_VERSION__', '9.8.7');
  });
  afterEach(async () => {
    updates.dismiss();
    await vaultStore.lock();
    themeStore.set('light');
    localStorage.removeItem('vult_key_view');
    uiStore.reset();
    ipc.mockReset();
    vi.unstubAllGlobals();
  });

  it('announces a release on the lock screen and prompts after unlock without installing', async () => {
    await vaultStore.lock();
    render(Page);
    render(UpdateDialog);
    ipc.mockResolvedValueOnce({ success: true, data: { version: '9.9.0', notes: 'Release details' } });
    await updates.check();
    expect(await screen.findByText(/Unlock to review the update/)).toBeTruthy();
    expect(screen.queryByRole('dialog')).toBeNull();
    ipc.mockResolvedValueOnce(undefined).mockResolvedValueOnce({ success: true, data: [] });
    await vaultStore.unlock('sample');
    expect(await screen.findByRole('dialog', { name: 'Update to Vult v9.9.0' })).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: 'Later' }));
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(ipc.mock.calls.map(call => call[0])).not.toContain('install_app_update');
  });

  it('waits for a key draft to close before prompting', async () => {
    await openVault();
    render(UpdateDialog);
    await fireEvent.click(screen.getByRole('button', { name: 'Add Key' }));
    await fireEvent.input(screen.getByLabelText('Key Name'), { target: { value: 'draft' } });
    ipc.mockResolvedValueOnce({ success: true, data: { version: '10.0.0', notes: 'New version' } });
    await updates.check();
    expect(screen.queryByRole('dialog', { name: /Update to Vult/ })).toBeNull();
    expect((screen.getByLabelText('Key Name') as HTMLInputElement).value).toBe('draft');
    await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(await screen.findByRole('dialog', { name: 'Update to Vult v10.0.0' })).toBeTruthy();
    expect(ipc).toHaveBeenCalledOnce();
  });

  it('waits for inline editing to finish without saving a cancelled change', async () => {
    await openVault();
    render(UpdateDialog);
    await fireEvent.click(screen.getAllByRole('button', { name: /Edit Key Name/ })[0]);
    const editor = screen.getByRole('textbox', { name: 'Key Name' });
    await fireEvent.input(editor, { target: { value: 'draft' } });
    ipc.mockResolvedValueOnce({ success: true, data: { version: '10.1.0', notes: 'New version' } });
    await updates.check();
    expect(screen.queryByRole('dialog', { name: /Update to Vult/ })).toBeNull();
    await fireEvent.keyDown(editor, { key: 'Escape' });
    expect(await screen.findByRole('dialog', { name: 'Update to Vult v10.1.0' })).toBeTruthy();
    expect(ipc).toHaveBeenCalledOnce();
  });

  it('shows the build version and an explanation before setup and unlock', async () => {
    ipc.mockResolvedValueOnce(false);
    await vaultStore.initialize();
    render(Page);
    expect(screen.getByText('Create your vault')).toBeTruthy();
    expect(screen.getByText('v9.8.7')).toBeTruthy();
    expect(screen.getByText(/encrypted on this device/)).toBeTruthy();
    await fireEvent.click(screen.getByLabelText('Toggle theme'));
    expect(document.documentElement.classList.contains('dark')).toBe(true);
    await vaultStore.lock();
    expect(await screen.findByText('Unlock your vault')).toBeTruthy();
    expect(screen.getByText('v9.8.7')).toBeTruthy();
    expect(screen.getByText(/encrypted on this device/)).toBeTruthy();
  });

  it('distinguishes same-named keys by app and clears search without an IPC request', async () => {
    await openVault();
    expect(screen.getByText('v9.8.7')).toBeTruthy();
    const search = screen.getByRole('textbox', { name: 'Search keys' });
    expect(screen.getAllByText('Access token')).toHaveLength(2);
    await fireEvent.input(search, { target: { value: 'beta' } });
    expect(screen.queryByText('Alpha')).toBeNull();
    expect(screen.getByText('Beta')).toBeTruthy();
    await fireEvent.click(screen.getByLabelText('Clear search'));
    expect(screen.getAllByText('Access token')).toHaveLength(2);
    expect(ipc).not.toHaveBeenCalled();
  });

  it('reveals on demand, masks on collapse and only copies on explicit request', async () => {
    await openVault();
    const details = screen.getAllByLabelText('View key details')[0];
    await fireEvent.click(details);
    expect(ipc).not.toHaveBeenCalled();
    ipc.mockResolvedValueOnce({ success: true, data: { key_value: 'sample-secret' } });
    await fireEvent.click(screen.getByLabelText('Reveal key'));
    expect(await screen.findByText('sample-secret')).toBeTruthy();
    expect(ipc).toHaveBeenCalledExactlyOnceWith('get_api_key', { id: '1' });
    await fireEvent.click(details);
    await fireEvent.click(details);
    expect(screen.queryByText('sample-secret')).toBeNull();
    ipc.mockResolvedValueOnce({ success: true, data: 'sample-secret' });
    await fireEvent.click(screen.getAllByLabelText('Copy key')[0]);
    expect(ipc).toHaveBeenLastCalledWith('copy_to_clipboard', { id: '1' });
  });

  it('groups by exact app name, keeps unassigned keys last and reveals search matches', async () => {
    await openVault(['Beta', 'Alpha', 'Beta', null, '', 'alpha']);
    await fireEvent.click(screen.getByRole('button', { name: 'By app' }));
    const headers = screen.getAllByRole('heading', { level: 2 });
    expect(headers).toHaveLength(4);
    expect(headers.at(-1)?.textContent).toMatch(/No app\s*2/);
    const beta = screen.getByRole('button', { name: /Beta\s*2/ });
    await fireEvent.click(beta);
    expect(screen.queryByText('Token 2')).toBeNull();
    expect(screen.getAllByText('Access token')).toHaveLength(1);
    await fireEvent.input(screen.getByLabelText('Search keys'), { target: { value: 'token 2' } });
    expect(screen.getByRole('button', { name: /Beta\s*1/ }).getAttribute('aria-expanded')).toBe('true');
    expect(screen.getByText('Token 2')).toBeTruthy();
    expect(screen.queryByText('Alpha')).toBeNull();
    await fireEvent.click(screen.getByLabelText('Clear search'));
    expect(screen.getAllByText('Access token')).toHaveLength(2);
    expect(ipc).not.toHaveBeenCalled();
  });

  it('restores the view preference and keeps actions bound to the correct key after grouping', async () => {
    localStorage.setItem('vult_key_view', 'app');
    await openVault(['Beta', 'Alpha']);
    expect(screen.getByLabelText('By app').getAttribute('aria-pressed')).toBe('true');
    await fireEvent.click(screen.getAllByLabelText('View key details')[0]);
    ipc.mockResolvedValueOnce({ success: true, data: { key_value: 'temporary' } });
    await fireEvent.click(screen.getByLabelText('Reveal key'));
    expect(ipc).toHaveBeenCalledExactlyOnceWith('get_api_key', { id: '2' });
    await fireEvent.click(screen.getByRole('button', { name: /Alpha\s*1/ }));
    await fireEvent.click(screen.getByRole('button', { name: /Alpha\s*1/ }));
    expect(screen.queryByText('temporary')).toBeNull();
    await fireEvent.click(screen.getByLabelText('List'));
    expect(localStorage.getItem('vult_key_view')).toBe('list');
    expect(screen.getAllByText('Access token')).toHaveLength(2);
  });
});
