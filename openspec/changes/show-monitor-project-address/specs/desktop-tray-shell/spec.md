## ADDED Requirements

### Requirement: Show the monitored project's Jenkins address

The existing job details disclosure SHALL show the full validated Open project address in both layouts and provide a keyboard-operable clipboard action for it. The destination SHALL derive from saved controller and job identity and preserve context paths and encoded job segments. An invalid destination SHALL offer no address or copy action. Copy SHALL follow existing job action precedence for navigation, hide and quit.

#### Scenario: Inspect and copy an encoded project address

- **WHEN** the user expands details and activates the project address copy action
- **THEN** the clipboard receives exactly the displayed address including the controller context and encoded path

#### Scenario: Keep the address available during a stale read

- **WHEN** the job has a validated destination and its observation is stale or has no build metadata
- **THEN** both layouts still offer that project address when details are expanded

#### Scenario: Suppress an unavailable destination

- **WHEN** a job key cannot produce a validated navigation destination
- **THEN** its details expose no project address or copy action
