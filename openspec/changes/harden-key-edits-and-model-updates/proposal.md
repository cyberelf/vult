## Why

Editing metadata currently decrypts the old key even when its value and names are unchanged. Locking can also race the write. Existing formal checks only cover auto-lock.

## What Changes

Limit decryption to renaming without replacement, zeroize temporary secrets, serialize committed edits with locking and verify key edits and signed desktop updates using TLC. Keep the existing schema, IPC and release format.
