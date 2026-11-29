## ADDED Requirements

### Requirement: Show Jenkins-reported names for history builds

The job snapshot request SHALL include Jenkins-reported culprit names for its last successful and last failed build references. Expanded Build details SHALL show available names with the corresponding build outcome and number. Missing, null or render-empty names SHALL leave the existing history summary available. Names SHALL follow the existing text safety, deduplication and rendering bounds. Opening the disclosure SHALL use the current accepted snapshot, including the saved-snapshot warning when stale, and SHALL issue no extra request.

#### Scenario: Latest build and last failure have different names

- **WHEN** a later build and the last failed build report different culprit names
- **THEN** expanded details show each name with its own build and outcome

#### Scenario: History reference has no names

- **WHEN** Jenkins supplies a history build number and timestamp with absent or empty culprit metadata
- **THEN** the monitor retains that history summary and displays only names supplied for other builds
