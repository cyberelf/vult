## Why

Global key-name uniqueness prevents different applications from using the same name. Native form submission also discards the draft before users can correct a conflict.

## What Changes

- Use the app and key name as the composite primary key. Retain UUIDs for existing references.
- Keep failed submissions open with an actionable inline error.
- **BREAKING** Upgrade the SQLite schema to v3. Older clients must use the pre-upgrade backup to roll back.

## Impact

The GUI, CLI and library share the same storage constraint. No new commands or changes to IPC payloads are required.
