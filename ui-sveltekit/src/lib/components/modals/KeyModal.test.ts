import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { uiStore } from '$lib/stores/ui';
import { vaultStore } from '$lib/stores/vault';
import KeyModal from './KeyModal.svelte';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

describe('KeyModal save', () => {
  afterEach(() => {
    vi.restoreAllMocks();
    vi.mocked(invoke).mockReset();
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
