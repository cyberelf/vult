## ADDED Requirements

### Requirement: Application-scoped key names
The vault SHALL enforce uniqueness of the pair of app name and key name during creation and update.

#### Scenario: Reuse a name
- **WHEN** only one field matches an existing entry
- **THEN** both entries SHALL be independently retrievable

#### Scenario: Duplicate pair
- **WHEN** both names match, treating an omitted and an empty app name as equivalent
- **THEN** the vault SHALL reject the write without changing either entry
- **AND** the form SHALL display a corrective message and retain all fields for retry

#### Scenario: Upgrade
- **WHEN** opening an older file-based vault
- **THEN** the application SHALL back up the vault and migrate the schema atomically preserving existing keys
