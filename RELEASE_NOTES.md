# Vult v0.2.8

## Edit a key without re-entering it

Leave **New API Key** blank to keep the current secret when changing an app, key name, URL or description. Enter a replacement only when rotating the key. You can also clear a URL or description.

## Get notified about new versions

Vult checks GitHub Releases at startup and every six hours by default. If a check fails, Vult retries when connectivity returns. While locked, Vult shows a notice. After unlocking or finishing an edit, you can review the release notes and decide whether to install.

Choose **Later** to silence reminders for that version until you quit Vult. **Settings → Software updates** lets you disable automatic checks or check manually.

## Security and reliability

- Changing a URL or description and replacing a key skip decryption of the old value. Renaming a key re-encrypts it under the new names and clears the temporary plaintext.
- Concurrent edits and vault locking now follow a consistent order. A failed PIN change rolls back the database transaction.
- If an older vault cannot migrate, Vult waits for rollback to finish before returning the error.
- New [TLA+ models](https://github.com/cyberelf/vult/tree/v0.2.8/formal/tla) check key edits and the signed update workflow.

## Updating from v0.2.6 or v0.2.7

Open **Settings → Software updates → Check for updates**, then choose **Review update** and **Install and restart**. Vult verifies the signed package before running the matching installer. This version does not change the database schema.

## Upgrading from v0.2.5 or earlier

Install this version manually once. Choose the same installer type you used previously. Future updates will select the matching installer automatically. The Windows x64 release includes MSI and NSIS installers, SHA-256 checksums and a signed-update manifest with signatures for both packages.

If you are upgrading from v0.2.4 or earlier, update all clients sharing the same vault. On first open, Vult saves a backup beside the database and upgrades the schema to v3. Earlier clients cannot open a v3 vault.

The Tauri signatures verify in-app updates. Windows may show an unknown publisher prompt because the installers do not carry an Authenticode signature.
