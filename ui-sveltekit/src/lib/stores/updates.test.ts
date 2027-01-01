import { get } from 'svelte/store';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { createUpdateStore } from './updates';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
const ipc = vi.mocked(invoke);
const offer = { success: true, data: { version: '1.2.3', notes: 'Release notes' } };
const current = { success: true, data: { version: null, notes: null } };

describe('desktop updates', () => {
  beforeEach(() => {
    localStorage.clear();
    ipc.mockReset();
  });

  it('checks once on startup and never installs without confirmation', async () => {
    ipc.mockResolvedValue(offer);
    const store = createUpdateStore();
    store.start();
    store.start();
    await vi.waitFor(() => expect(get(store).status).toBe('available'));
    expect(get(store).dialog).toBe(false);
    expect(get(store).offer?.notes).toBe('Release notes');
    store.review();
    store.dismiss();
    await store.install();
    expect(get(store).dismissed).toBe(true);
    expect(ipc).toHaveBeenCalledOnce();
    expect(ipc).toHaveBeenCalledWith('check_app_update', undefined);
  });

  it('remembers opting out but allows a manual check', async () => {
    createUpdateStore().setAutomatic(false);
    const store = createUpdateStore();
    store.start();
    expect(get(store).automatic).toBe(false);
    expect(ipc).not.toHaveBeenCalled();
    ipc.mockResolvedValue(current);
    await store.check();
    expect(get(store).status).toBe('current');
  });

  it('keeps offline errors out of the startup flow and supports retry', async () => {
    ipc.mockRejectedValueOnce('Offline').mockResolvedValueOnce(current);
    const store = createUpdateStore();
    store.start();
    await vi.waitFor(() => expect(get(store).error).toBe('Offline'));
    expect(get(store).dialog).toBe(false);
    await store.check();
    expect(get(store).error).toBe('');
  });

  it('only submits the offered version and blocks concurrent installs and checks', async () => {
    ipc.mockResolvedValueOnce(offer).mockResolvedValueOnce({ success: true, data: true });
    const store = createUpdateStore();
    await Promise.all([store.check(), store.check()]);
    store.review();
    await Promise.all([store.install(), store.install(), store.check()]);
    store.dismiss();
    expect(get(store).dialog).toBe(true);
    expect(ipc).toHaveBeenCalledTimes(2);
    expect(ipc).toHaveBeenLastCalledWith('install_app_update', { version: '1.2.3' });
  });

  it('clears a rejected offer and does not silently install a replacement', async () => {
    ipc.mockResolvedValueOnce(offer)
      .mockResolvedValueOnce({ success: false, error: 'Verification failed' })
      .mockResolvedValueOnce(current);
    const store = createUpdateStore();
    await store.check();
    store.review();
    await store.install();
    expect(get(store).error).toBe('Verification failed');
    expect(get(store).offer).toBeNull();
    await store.check();
    expect(get(store).status).toBe('current');
    expect(get(store).dialog).toBe(false);
  });
});
