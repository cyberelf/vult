## ADDED Requirements

### Requirement: Check for stable updates
The GUI SHALL check GitHub Releases independently of vault initialization and provide a manual check and a persistent startup preference.

#### Scenario: Offline launch
- **WHEN** GitHub is unavailable or the release has no manifest
- **THEN** normal vault operations SHALL remain available and Settings SHALL offer a retry

#### Scenario: Newer release
- **WHEN** a later stable release provides a matching installer
- **THEN** the GUI SHALL present the version and release notes and allow postponement

### Requirement: Confirm and verify updates
The application SHALL install only verified packages from the project's GitHub releases after explicit consent.

#### Scenario: Installation
- **WHEN** the user approves the offered version
- **THEN** Vult SHALL verify the matching package, lock the vault and initiate installation and restart

#### Scenario: Invalid or stale update
- **WHEN** the signature, version, repository or installer does not match
- **THEN** Vult SHALL refuse installation and allow a new check
