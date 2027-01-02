import { get, writable } from 'svelte/store';
import { checkAppUpdate, installAppUpdate, isTauriAvailable } from '$lib/services/tauri';
import type { UpdateInfo } from '$lib/types';

const checkInterval = 6 * 60 * 60 * 1000;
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
  let timer: number | undefined;
  let deferredVersion: string | null = null;

  function schedule() {
    window.clearInterval(timer);
    timer = undefined;
    if (started && get(state).automatic) {
      timer = window.setInterval(() => void runCheck(true), checkInterval);
      void runCheck(true);
    }
  }

  function retryWhenOnline() {
    if (get(state).status === 'error') void runCheck(true);
  }

  function setAutomatic(automatic: boolean) {
    try {
      localStorage.setItem(preference, String(automatic));
      patch({ automatic });
      if (started) schedule();
    } catch {
      patch({ error: 'Could not save the update preference on this device.' });
    }
  }

  async function runCheck(background: boolean) {
    const { status, automatic, dialog } = get(state);
    if (background && (!started || !automatic || dialog)) return;
    if (status === 'checking' || status === 'installing') return;
    patch({ status: 'checking', error: '', offer: null });
    try {
      const offer = await checkAppUpdate();
      if (background && (!started || !get(state).automatic)) {
        patch({ status: 'idle' });
        return;
      }
      patch(offer.version
        ? { status: 'available', offer, dismissed: background && offer.version === deferredVersion }
        : { status: 'current', dialog: false, dismissed: false });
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
    window.addEventListener('online', retryWhenOnline);
    schedule();
  }

  function stop() {
    if (!started) return;
    started = false;
    window.clearInterval(timer);
    timer = undefined;
    window.removeEventListener('online', retryWhenOnline);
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
    subscribe: state.subscribe, start, stop, setAutomatic, check: () => runCheck(false), install,
    review: () => { if (get(state).offer) patch({ dialog: true }); },
    dismiss: () => {
      const { status, offer } = get(state);
      if (status === 'installing') return;
      if (offer?.version) deferredVersion = offer.version;
      patch({ dialog: false, dismissed: true });
    },
  };
}

export const updates = createUpdateStore();
