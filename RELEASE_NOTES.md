# Vult v0.2.7

## Group keys by app

Select **By app** next to the search box to group your keys. Each group shows a count and can be collapsed. Search opens matching groups. Keys without an app appear under **No app**. Choose **List** to go back. Vult remembers your view on this device.

## Desktop improvements

- A new shield icon and vault illustration accompany a short introduction. The installed version is visible before and after unlocking.
- The key list, search, settings and dialogs now adapt to narrow windows and both color themes.
- Revealing a key leaves the clipboard unchanged. Use **Copy** when you want to copy it.

## Updating from v0.2.6

Open **Settings → Software updates → Check for updates**, then choose **Review update** and **Install and restart**. Vult verifies the signed package before running the matching installer. This version does not change the database schema.

## Upgrading from v0.2.5 or earlier

Install this version manually once. Choose the same installer type you used previously. Future updates will select the matching installer automatically. The Windows x64 release includes MSI and NSIS installers, SHA-256 checksums and a signed-update manifest with signatures for both packages.

If you are upgrading from v0.2.4 or earlier, update all clients sharing the same vault. On first open, Vult saves a backup beside the database and upgrades the schema to v3. Earlier clients cannot open a v3 vault.

The Tauri signatures verify in-app updates. Windows may show an unknown publisher prompt because the installers do not carry an Authenticode signature.
