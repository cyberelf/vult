## Update lifecycle

Use the existing signed GitHub feed and Rust version comparator. Check on startup, every six hours and after reconnecting following an error. Reuse the stored preference. Run one request at a time and remove listeners and timers on teardown. Hide background failures outside Settings. Show a small notice while locked, then open the confirmation dialog when the vault is available and editing is finished. Remember a deferred version for the session only. Installation still requires explicit confirmation.

## Key edits

The edit form starts with a blank replacement field. Send only changed fields. Omit blank replacement secrets and keep nonblank replacements intact. The service already preserves and re-encrypts the existing value as necessary on rename. Distinguish absent optional metadata from explicit null in the update payload. Keep failures in the dialog and never prefill a decrypted secret.

## Verification

Exercise timer teardown, preference changes, error recovery, delayed prompts, manual checks, postponement, metadata updates, rename, clearing, replacement and conflicts. Run project checks and both test suites. Use mocked IPC in browser checks.
