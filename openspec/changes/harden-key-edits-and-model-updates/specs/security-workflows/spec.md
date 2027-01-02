## ADDED Requirements

### Requirement: Protected key edits
The service SHALL retain key material unless replaced and serialize edits with vault locking.

#### Scenario: Edit a description or URL
- **WHEN** no name or secret changes
- **THEN** the service SHALL leave the encrypted payload untouched without decrypting it

#### Scenario: Rebind or replace
- **WHEN** the names change or a replacement is supplied
- **THEN** the service SHALL only decrypt when it must preserve the existing value, encrypt under the final names and clear temporary plaintext on exit

#### Scenario: Lock or conflict
- **WHEN** a lock competes with an edit or an edit violates uniqueness
- **THEN** an admitted edit SHALL finish before lock completion and a denied or failed edit SHALL leave the row unchanged

### Requirement: Executable safety models
The repository SHALL include runnable finite TLC checks for edit and installation safety.

#### Scenario: Model check
- **WHEN** the verification script runs
- **THEN** it SHALL check auto-lock, key preservation, isolation of plaintext, encryption context, uniqueness, atomicity, lock ordering, update consent, signature, version and installer exclusion
