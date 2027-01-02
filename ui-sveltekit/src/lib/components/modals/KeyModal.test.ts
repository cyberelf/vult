import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { uiStore } from '$lib/stores/ui';
import { vaultStore } from '$lib/stores/vault';
import type { ApiKey } from '$lib/types';
import KeyModal from './KeyModal.svelte';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

describe('KeyModal save', () => {
  afterEach(() => {
    vi.restoreAllMocks();
    vi.mocked(invoke).mockReset();
  });

  const existing: ApiKey = {
    id: 23, app_name: 'GitHub', key_name: 'token', key_value: 'masked',
    api_url: 'https://example.org', description: 'old', created_at: '', updated_at: '',
  };

  it('allows renaming and clearing metadata without reading or sending the secret', async () => {
    const close = vi.spyOn(uiStore, 'closeModal').mockImplementation(() => {});
    vi.spyOn(uiStore, 'showToast').mockImplementation(() => {});
    vi.spyOn(vaultStore, 'updateKey').mockImplementation(() => {});
    vi.mocked(invoke).mockResolvedValueOnce({ success: true, data: existing });
    render(KeyModal, { open: true, mode: 'edit', keyData: existing });
    const secret = screen.getByLabelText('New API Key (Optional)') as HTMLInputElement;
    expect(secret.value).toBe('');
    expect(secret.required).toBe(false);
    for (const [label, value] of Object.entries({
      'App Name': 'Other', 'Key Name': 'renamed', 'API URL (Optional)': '', 'Description (Optional)': '',
    })) {
      await fireEvent.input(screen.getByLabelText(label), { target: { value } });
    }
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    await waitFor(() => expect(close).toHaveBeenCalledOnce());
    expect(invoke).toHaveBeenCalledExactlyOnceWith('update_api_key', { input: {
      id: '23', app_name: 'Other', key_name: 'renamed', api_url: null, description: null,
    } });
  });

  it('keeps the draft after a rename conflict and sends only explicit replacements', async () => {
    vi.mocked(invoke).mockRejectedValueOnce('duplicate_key').mockResolvedValueOnce({ success: true, data: existing });
    vi.spyOn(uiStore, 'showToast').mockImplementation(() => {});
    render(KeyModal, { open: true, mode: 'edit', keyData: existing });
    const name = screen.getByLabelText('Key Name') as HTMLInputElement;
    const secret = screen.getByLabelText('New API Key (Optional)');
    await fireEvent.input(name, { target: { value: 'in-use' } });
    await fireEvent.input(secret, { target: { value: '   ' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    expect((await screen.findByRole('alert')).textContent).toContain('Change App Name or Key Name');
    expect(name.value).toBe('in-use');
    expect(invoke).toHaveBeenCalledExactlyOnceWith('update_api_key', { input: { id: '23', key_name: 'in-use' } });
    await fireEvent.input(name, { target: { value: 'token' } });
    await fireEvent.input(secret, { target: { value: ' replacement ' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    expect(invoke).toHaveBeenLastCalledWith('update_api_key', { input: { id: '23', key_value: ' replacement ' } });
  });

  it('still requires a nonblank secret when adding', async () => {
    render(KeyModal, { open: true, mode: 'add' });
    const secret = screen.getByLabelText('API Key') as HTMLInputElement;
    expect(secret.required).toBe(true);
    await fireEvent.input(screen.getByLabelText('Key Name'), { target: { value: 'token' } });
    await fireEvent.input(secret, { target: { value: '   ' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    expect((await screen.findByRole('alert')).textContent).toContain('API key is required');
    expect(invoke).not.toHaveBeenCalled();
  });

  it('keeps the entire draft on conflict and saves after changing only the app', async () => {
    const close = vi.spyOn(uiStore, 'closeModal').mockImplementation(() => {});
    const add = vi.spyOn(vaultStore, 'addKey').mockImplementation(() => {});
    vi.spyOn(uiStore, 'showToast').mockImplementation(() => {});
    vi.mocked(invoke).mockRejectedValueOnce('duplicate_key').mockResolvedValueOnce({
      success: true, data: { id: 'new-id', app_name: 'Other', key_name: 'token' },
    });
    render(KeyModal, { open: true, mode: 'add' });
    const fields = {
      'App Name': 'Example',
      'Key Name': 'token',
      'API Key': 'test-secret',
      'API URL (Optional)': 'https://example.com/',
      'Description (Optional)': 'Test entry',
    };
    for (const [label, value] of Object.entries(fields)) {
      await fireEvent.input(screen.getByLabelText(label), { target: { value } });
    }
    const form = screen.getByRole('dialog').querySelector('form')!;
    expect(await fireEvent.submit(form)).toBe(false);
    const alert = await screen.findByRole('alert');
    expect(alert.textContent).toContain('Change App Name or Key Name');
    expect(document.activeElement).toBe(alert);
    expect(close).not.toHaveBeenCalled();
    expect(add).not.toHaveBeenCalled();
    for (const [label, value] of Object.entries(fields)) {
      expect((screen.getByLabelText(label) as HTMLInputElement).value).toBe(value);
    }
    await fireEvent.input(screen.getByLabelText('App Name'), { target: { value: 'Other' } });
    expect(screen.queryByRole('alert')).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    await waitFor(() => expect(close).toHaveBeenCalledOnce());
    expect(add).toHaveBeenCalledOnce();
    expect(invoke).toHaveBeenLastCalledWith('create_api_key', { input: {
      app_name: 'Other', key_name: 'token', key_value: 'test-secret',
      api_url: 'https://example.com/', description: 'Test entry',
    } });
  });

  it('retains a failed draft until the dialog is closed and reopened', async () => {
    vi.mocked(invoke).mockRejectedValueOnce('Vault is locked. Unlock it and try again.');
    const { rerender } = render(KeyModal, { open: true, mode: 'add' });
    await fireEvent.input(screen.getByLabelText('Key Name'), { target: { value: 'token' } });
    await fireEvent.input(screen.getByLabelText('API Key'), { target: { value: 'test-secret' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    expect((await screen.findByRole('alert')).textContent).toContain('Vault is locked');
    expect((screen.getByLabelText('API Key') as HTMLInputElement).value).toBe('test-secret');
    await rerender({ open: false, mode: 'add' });
    await rerender({ open: true, mode: 'add' });
    expect(screen.queryByRole('alert')).toBeNull();
    expect((screen.getByLabelText('API Key') as HTMLInputElement).value).toBe('');
  });
});

describe('KeyModal secret controls', () => {
  it('generates a masked random secret in add mode', async () => {
    render(KeyModal, { open: true, mode: 'add' });

    const input = screen.getByLabelText('API Key') as HTMLInputElement;
    expect(input.type).toBe('password');

    await fireEvent.click(screen.getByRole('button', { name: 'Generate random secret' }));

    expect(input.value).toHaveLength(32);
    expect(input.value).toMatch(/^[A-Za-z0-9_-]+$/);
    expect(input.type).toBe('password');
  });

  it('toggles whether the API key is masked', async () => {
    render(KeyModal, { open: true, mode: 'add' });

    const input = screen.getByLabelText('API Key') as HTMLInputElement;
    await fireEvent.click(screen.getByRole('button', { name: 'Review API key' }));
    expect(input.type).toBe('text');

    await fireEvent.click(screen.getByRole('button', { name: 'Hide API key' }));
    expect(input.type).toBe('password');
  });

  it('does not offer random generation while editing an existing key', () => {
    render(KeyModal, {
      open: true,
      mode: 'edit',
    });

    expect(
      screen.queryByRole('button', { name: 'Generate random secret' })
    ).toBeNull();
    expect(screen.queryByRole('button', { name: 'Review API key' })).not.toBeNull();
  });
});
