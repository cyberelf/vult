## Boundaries

The main window manages preferences and consent. The Rust GUI adapter uses the official Tauri updater with a fixed GitHub Releases HTTPS endpoint and an embedded public key. No private signing material ships with Vult. Existing authentication services retain control of locking. Background work must not reset the inactivity timer.

~~~mermaid
sequenceDiagram
  participant UI as Main window
  participant Rust as GUI adapter
  participant GH as GitHub Releases
  participant OS as Installer
  UI->>Rust: Check at launch or on demand
  Rust->>GH: GET latest/download/latest.json
  Rust-->>UI: New stable version and plain text notes, current or error
  UI->>Rust: Confirm advertised version
  Rust->>GH: Download matching installer
  Rust->>Rust: Verify signature and lock vault
  Rust->>OS: Install and restart
~~~

## Trust and failure handling

- Treat metadata as untrusted. Use stable semantic versions, restrict asset URLs to this repository and never render remote HTML. Keep installer selection and verification outside the webview.
- Tauri verifies updates using its standard signing format. A release operator holds a dedicated private key outside the checkout. Protect local signing credentials using Windows DPAPI. Back up signing credentials before distributing the first build. Key loss requires a manual trust reset.
- A rejected download or signature must never start an installer. Timeouts and missing manifests must leave the vault usable. Avoid concurrent downloads and stale confirmations. A failed install after locking leaves the vault locked.
- Use the installed bundle type to select a platform manifest entry. The Windows publishing path covers x64 MSI and NSIS. Other targets need a matching signed artifact before an update can be offered.

## References

[Tauri updater](https://v2.tauri.app/plugin/updater/) and [Rust updater API](https://docs.rs/tauri-plugin-updater/2/tauri_plugin_updater/).
