# Publishing desktop updates

Vult reads [latest.json](https://github.com/cyberelf/vult/releases/latest/download/latest.json) from the latest stable GitHub Release. A draft, prerelease, tag alone or installer without a manifest cannot deliver an update. Vult v0.2.5 and earlier need one manual installation.

## Signing identity

Keep the dedicated Tauri private key outside the repository. On the Windows release machine the default path is `$HOME\.tauri\vult-updater.key.dpapi`. The matching public key is in the adjacent `.dpapi.pub` file and in `tauri.conf.json`. The local signer uses Windows DPAPI under the release operator's account. Copying the encrypted file alone to another computer does not transfer the signing identity.

Keep a protected, recoverable backup of the signing identity. Loss of the private key requires a manual upgrade to a build that trusts a replacement. Never upload the private key, its DPAPI file or a password. Tauri update signatures are separate from Windows Authenticode.

Use the project-local Tauri CLI for signing. If signing fails after a toolchain upgrade, check compatibility with the last known working CLI before changing keys. Existing installations only trust the public key they shipped with.

## Build and verify

1. Update Cargo.toml, Cargo.lock, VERSION, tauri.conf.json, CHANGELOG.md and RELEASE_NOTES.md. Use a stable version such as `0.2.6`. Run the project quality checks and test suites.
2. On Windows x64 with PowerShell 7, Node, npm and the Rust toolchain, run the following from the repository root.

~~~powershell
npm ci --prefix ui-sveltekit
./scripts/build-windows-release.ps1
~~~

The script uses the project-local CLI. It signs the two installer files with the app version, builds separate `windows-x86_64-msi` and `windows-x86_64-nsis` entries and writes `dist/v<version>/latest.json`. The optional `-Notes` argument replaces the changelog text shown in Vult. Use plain text. The final Rust test runs the actual Tauri verifier against both installers and rejects modified bytes and a mismatched version. Do not publish if verification fails.

## Publish

Push the tested commit and its matching `v<version>` tag. Create a draft release for the tag. Attach the original MSI and EXE without renaming them, both public `.sig` files, `SHA256SUMS.txt` and `latest.json` from the verified folder. Check the uploaded digests before making the draft the latest stable release. Future stable releases must keep including a manifest.

From an older updater-enabled installation, use **Settings → Software updates → Check for updates**. Check the displayed version, defer once, then install in a test environment. Confirm that the app restarts locked, existing keys remain readable after unlocking and another check reports the current version. Test both MSI and NSIS.

## Recovery

An unavailable manifest, a missing platform, an invalid signature or a rejected download leaves the installed version in place. If a published version needs correction, publish a higher patch version. Earlier binaries may be incompatible with newer database schemas. Never overwrite an active vault with an older backup.

See the [Tauri updater guide](https://v2.tauri.app/plugin/updater/) for the static manifest and signing format.
