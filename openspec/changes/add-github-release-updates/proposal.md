## Why

Users currently need to find a GitHub release and choose an installer by hand. Vult should offer updates without interrupting access to the vault or mixing MSI and NSIS installations.

## What Changes

- Check the latest stable GitHub release on desktop startup, with an opt-out and a manual check in Settings.
- Present version and notes, require confirmation, verify the package and lock before installation.
- Build signed Windows release artifacts and a static updater manifest. Older clients require one manual upgrade.

## Impact

Desktop GUI, release tooling and documentation only. No changes to vault storage, encryption, CLI commands or authentication policy.
