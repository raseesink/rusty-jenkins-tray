## MODIFIED Requirements

### Requirement: Display grouped build status from the native tray

The native tray menu SHALL offer **Display build status** on macOS and Windows, including in isolated fixture preview. It SHALL open and focus the current session's window on a scrollable, read-only build status view with a keyboard-accessible Back button. Back SHALL restore the originating page, including monitor search and filters. Navigation SHALL follow the existing cleanup, accepted import, hide and shutdown rules.

The view SHALL show all observed monitored jobs grouped by effective tray health in descending severity, including successful jobs even when they form the only group. Rows SHALL identify the monitored path and use stable job identity order within a group. For each configured controller, the row SHALL show its display name and its exact canonical address, including any Jenkins context path. The address SHALL wrap at the minimum supported window size. Rows SHALL identify building, stuck and stale observations where applicable. If no observations exist, the view SHALL say so.

Failed and unstable rows SHALL show available Jenkins-reported culprits explicitly associated with the last failed build number. Culprit names SHALL follow the existing plain-text rendering bounds and deduplication policy. Displayed paths, controller names and culprit names SHALL replace control characters, Unicode line separators and directional controls with spaces. The view SHALL use the session's existing observations and SHALL NOT initiate requests, modify settings or job state, or touch live services from fixture preview.

#### Scenario: Open status from a hidden monitor

- **WHEN** the user selects **Display build status** from the tray with an active search or filter in the hidden monitor
- **THEN** the existing window opens on build status with every observed job and Back restores the previous monitor filter and search

#### Scenario: Mixed health and contributors

- **WHEN** observed jobs include an unstable or failed job with last-failure culprits and healthy or acknowledged jobs
- **THEN** affected jobs and healthy jobs appear under their effective result headings, with available contributors labeled by the last failed build number

#### Scenario: No observations or stale observations

- **WHEN** a session has no observations or an observation could not be refreshed
- **THEN** the view explains the empty state or identifies the stale row and suppresses obsolete activity, as applicable

#### Scenario: Distinguish identical job paths on controllers with the same name

- **WHEN** observed jobs on two configured controllers have the same path and both controllers have the same display name
- **THEN** each job row shows the address of the controller that reported it, including any Jenkins context path
