# Vult v0.2.6

## Desktop updates from GitHub Releases

Vult checks for a new stable release when you start the app. After unlocking, select **Review update** to read the release notes. Choose **Later** to keep working, or **Install and restart** to download the update. Vult verifies the signed package and version before locking the vault and running the installer.

In **Settings → Software updates**, you can check manually or turn off startup checks. You can still use the vault offline.

## Upgrading from v0.2.5 or earlier

Install this version manually once. Choose the same installer type you used previously. Future updates will select the matching installer automatically. The Windows x64 release includes MSI and NSIS installers, SHA-256 checksums and a signed-update manifest with signatures for both packages.

If you are upgrading from v0.2.4 or earlier, update all clients sharing the same vault. On first open, Vult saves a backup beside the database and upgrades the schema to v3. Earlier clients cannot open a v3 vault.

The Tauri signatures verify in-app updates. Windows may show an unknown publisher prompt because the installers do not carry an Authenticode signature.
