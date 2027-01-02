## ADDED Requirements

### Requirement: Prompt on new stable releases

Vult SHALL offer newer stable versions automatically when checks are enabled without interrupting key editing or installing without consent.

#### Scenario: A release appears during use
- **WHEN** a scheduled check finds a release during editing
- **THEN** Vult SHALL wait until editing finishes before opening the update dialog

#### Scenario: A user declines the current release
- **WHEN** the same release appears again during this run after Later
- **THEN** Vult SHALL suppress the automatic prompt and allow manual review

#### Scenario: Checks disabled
- **WHEN** automatic checks are disabled
- **THEN** Vult SHALL allow only manual checks

### Requirement: Edit without replacing the key

Vult SHALL require a secret on creation and allow optional replacement during editing.

#### Scenario: Edit metadata alone
- **WHEN** the replacement field is blank during an edit
- **THEN** Vult SHALL preserve the existing secret and apply metadata changes including clearing optional fields

#### Scenario: Replace the secret
- **WHEN** a user supplies a nonblank replacement
- **THEN** Vult SHALL submit the replacement exactly as entered
