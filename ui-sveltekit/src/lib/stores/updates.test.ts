import { get } from 'svelte/store';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { createUpdateStore } from './updates';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
const ipc = vi.mocked(invoke);
const offer = { success: true, data: { version: '1.2.3', notes: 'Release notes' } };
const current = { success: true, data: { version: null, notes: null } };

describe('desktop updates', () => {
  let store: ReturnType<typeof createUpdateStore>;
  beforeEach(() => {
    localStorage.clear();
    ipc.mockReset();
    store = createUpdateStore();
  });

  afterEach(() => {
    store.stop();
    vi.useRealTimers();
  });

  it('checks once on startup and never installs without confirmation', async () => {
    ipc.mockResolvedValue(offer);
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
    store.start();
    expect(get(store).automatic).toBe(false);
    expect(ipc).not.toHaveBeenCalled();
    ipc.mockResolvedValue(current);
    await store.check();
    expect(get(store).status).toBe('current');
  });

  it('keeps offline errors out of the startup flow and supports retry', async () => {
    ipc.mockRejectedValueOnce('Offline').mockResolvedValueOnce(current);
    store.start();
    await vi.waitFor(() => expect(get(store).error).toBe('Offline'));
    expect(get(store).dialog).toBe(false);
    await store.check();
    expect(get(store).error).toBe('');
  });

  it('only submits the offered version and blocks concurrent installs and checks', async () => {
    ipc.mockResolvedValueOnce(offer).mockResolvedValueOnce({ success: true, data: true });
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
    await store.check();
    store.review();
    await store.install();
    expect(get(store).error).toBe('Verification failed');
    expect(get(store).offer).toBeNull();
    await store.check();
    expect(get(store).status).toBe('current');
    expect(get(store).dialog).toBe(false);
  });

  it('checks periodically, respects Later for that version and stops on teardown', async () => {
    vi.useFakeTimers();
    const interval = 6 * 60 * 60 * 1000;
    ipc.mockResolvedValueOnce(current).mockResolvedValueOnce(offer).mockResolvedValueOnce(offer)
      .mockResolvedValueOnce({ success: true, data: { version: '1.2.4', notes: null } });
    store.start();
    await vi.advanceTimersByTimeAsync(interval);
    expect(get(store).offer?.version).toBe('1.2.3');
    store.review();
    await vi.advanceTimersByTimeAsync(interval);
    expect(ipc).toHaveBeenCalledTimes(2);
    store.dismiss();
    await vi.advanceTimersByTimeAsync(interval);
    expect(get(store).dismissed).toBe(true);
    await vi.advanceTimersByTimeAsync(interval);
    expect(get(store).dismissed).toBe(false);
    expect(get(store).offer?.version).toBe('1.2.4');
    store.stop();
    await vi.advanceTimersByTimeAsync(interval);
    expect(ipc).toHaveBeenCalledTimes(4);
    expect(vi.getTimerCount()).toBe(0);
  });

  it('retries on reconnect, honors opt-out immediately and resumes when enabled', async () => {
    vi.useFakeTimers();
    ipc.mockRejectedValueOnce('offline').mockResolvedValue(current);
    store.start();
    await vi.advanceTimersByTimeAsync(0);
    window.dispatchEvent(new Event('online'));
    await vi.advanceTimersByTimeAsync(0);
    expect(get(store).status).toBe('current');
    store.setAutomatic(false);
    window.dispatchEvent(new Event('online'));
    await vi.advanceTimersByTimeAsync(24 * 60 * 60 * 1000);
    expect(ipc).toHaveBeenCalledTimes(2);
    store.setAutomatic(true);
    await vi.advanceTimersByTimeAsync(0);
    expect(ipc).toHaveBeenCalledTimes(3);
  });
});
