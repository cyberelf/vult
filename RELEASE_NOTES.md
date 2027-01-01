# Vult v0.2.5

## Saving keys

- Different apps can now use the same key name. For example, GitHub and GitLab can each have a key called `token`.
- If an app already has a key with that name, Vult explains the conflict in the dialog. Change either name and save again without re-entering the secret, URL or description.
- An empty app name and an omitted app name count as the same app. Closing the dialog discards the draft.

## Before upgrading

**Update all clients that open the same vault.** On first open, Vult upgrades the database to schema v3. Earlier versions cannot open the upgraded file.

Vult saves a backup beside the database before migration, using a name such as `vault.db.<timestamp>.bak`. Keep it secure. If you need to return to an earlier version, use a copy of that backup. It contains only the data saved before the upgrade.

## Windows x64 downloads

Choose one installer. Use [the EXE installer](https://github.com/cyberelf/vult/releases/download/v0.2.5/Vult_0.2.5_x64-setup.exe) for a standard installation or [the MSI package](https://github.com/cyberelf/vult/releases/download/v0.2.5/Vult_0.2.5_x64_en-US.msi) for Windows Installer deployments. [SHA256SUMS.txt](https://github.com/cyberelf/vult/releases/download/v0.2.5/SHA256SUMS.txt) lists the checksums for both files.
