## ADDED Requirements

### Requirement: Desktop identity
Vult SHALL show its build version on setup, unlock and vault screens and explain local encrypted API key storage before sign-in.

#### Scenario: Open a locked vault
- **WHEN** the unlock screen appears
- **THEN** the user can read the version and purpose without authenticating

### Requirement: Responsive key management
The vault SHALL keep both names, masked values and key actions accessible in light and dark themes at narrow and desktop widths.

#### Scenario: Inspect an entry
- **WHEN** the user expands a key
- **THEN** the key stays masked until explicitly revealed and the clipboard remains unchanged until Copy is selected

### Requirement: Group keys by application
Users SHALL be able to switch between a flat list and collapsible application groups, retaining their view preference when local storage is available.

#### Scenario: Search within the grouped view
- **WHEN** a user searches for a key from a collapsed group
- **THEN** matching groups open, counts reflect filtered keys and nonmatching groups disappear

#### Scenario: Manage unassigned keys
- **WHEN** multiple keys have no app name
- **THEN** they share one group separate from named apps, with the same actions as in the flat list
