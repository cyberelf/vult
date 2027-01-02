## Boundaries and threats

The webview can submit a patch but must never receive the old secret from a save. A malicious or stale patch may collide, race another edit or arrive during a lock. Treat network responses as untrusted. Trust the authenticated local app for user intent and the existing native updater for version-bound signature verification. Neither TLC model proves cryptography or detects a compromised webview.

## Edit sequence

```mermaid
sequenceDiagram
    participant UI
    participant KeyService
    participant AuthService
    participant SQLite
    participant CryptoService
    UI->>KeyService: ID and changed fields
    KeyService->>AuthService: Borrow unlocked session until commit
    KeyService->>SQLite: BEGIN IMMEDIATE and read metadata
    alt replacement
        KeyService->>CryptoService: Encrypt supplied value under final names
    else names changed
        KeyService->>SQLite: Fetch encrypted payload
        KeyService->>CryptoService: Decrypt under old names and encrypt under new names
    end
    KeyService->>SQLite: Write metadata and any new ciphertext atomically
    KeyService->>AuthService: Release session
    KeyService-->>UI: Metadata and mask or error
```

Use the existing per-vault [Tokio RwLock](https://docs.rs/tokio/latest/tokio/sync/struct.RwLock.html) before SQLite. A lock waits for admitted edits and a locked session denies admission. Do not recursively acquire a read guard. Serialize read-modify-write with [SQLite transactions](https://www.sqlite.org/lang_transaction.html). A busy database, invalid encrypted payload or duplicate pair must leave the previous row intact. Use [Zeroizing](https://docs.rs/zeroize/latest/zeroize/struct.Zeroizing.html) for owned secret buffers, including error exits. Release them before awaiting the write. No additional storage, credentials, OS APIs or algorithms. This applies to service edits, not deliberate read/reveal APIs or the independent low-level database API.

## Desktop update sequence

```mermaid
sequenceDiagram
    participant UI
    participant Native
    participant Feed
    participant Auth
    UI->>Native: Check
    Native->>Feed: Fetch release manifest
    Native-->>UI: Newer stable matching offer
    UI->>Native: Confirm exact version
    Native->>Feed: Download and verify signed version
    Native->>Auth: Lock and acquire transition guard
    Native->>Native: Recheck locked and hand off installer
```

The pending offer mutex excludes concurrent installs. An offer mismatch, failed verification, failed lock or reopened vault prevents handoff. No OS installer runs in tests. Use finite models, adversarial outcomes, Rust regression tests and existing frontend tests. Model scope excludes process crashes, cross-process session coordination and arbitrary task cancellation during SQL execution.
