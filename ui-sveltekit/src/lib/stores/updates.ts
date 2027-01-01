import { get, writable } from 'svelte/store';
import { checkAppUpdate, installAppUpdate, isTauriAvailable } from '$lib/services/tauri';
import type { UpdateInfo } from '$lib/types';

const preference = 'vult_check_updates_on_startup';
type Status = 'idle' | 'checking' | 'current' | 'available' | 'installing' | 'error';
interface State {
  automatic: boolean;
  status: Status;
  offer: UpdateInfo | null;
  dismissed: boolean;
  dialog: boolean;
  error: string;
}

export function createUpdateStore() {
  const state = writable<State>({
    automatic: true, status: 'idle', offer: null, dismissed: false, dialog: false, error: '',
  });
  const patch = (changes: Partial<State>) => state.update(s => ({ ...s, ...changes }));
  let started = false;

  function setAutomatic(automatic: boolean) {
    try {
      localStorage.setItem(preference, String(automatic));
      patch({ automatic });
    } catch {
      patch({ error: 'Could not save the update preference on this device.' });
    }
  }

  async function check() {
    const { status } = get(state);
    if (status === 'checking' || status === 'installing') return;
    patch({ status: 'checking', error: '', offer: null, dismissed: false });
    try {
      const offer = await checkAppUpdate();
      patch(offer.version ? { status: 'available', offer } : { status: 'current', dialog: false });
    } catch (error) {
      patch({ status: 'error', error: error instanceof Error ? error.message : 'Update check failed.' });
    }
  }

  function start() {
    if (started || !isTauriAvailable()) return;
    started = true;
    let automatic = false;
    try {
      automatic = localStorage.getItem(preference) !== 'false';
    } catch {
      // Without access to the stored preference, only allow manual checks.
    }
    patch({ automatic });
    if (automatic) void check();
  }

  async function install() {
    const { offer, status, dialog } = get(state);
    if (!dialog || status !== 'available' || !offer?.version) return;
    patch({ status: 'installing', error: '' });
    try {
      await installAppUpdate(offer.version);
      // The native updater exits or requests a restart on success.
    } catch (error) {
      patch({ status: 'error', offer: null, error: error instanceof Error ? error.message : 'Update failed.' });
    }
  }

  return {
    subscribe: state.subscribe, start, setAutomatic, check, install,
    review: () => { if (get(state).offer) patch({ dialog: true }); },
    dismiss: () => {
      if (get(state).status !== 'installing') patch({ dialog: false, dismissed: true });
    },
  };
}

export const updates = createUpdateStore();
