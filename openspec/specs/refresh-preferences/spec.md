# Refresh preferences Specification

## Purpose

Let users durably choose the delay between completed monitoring batches without losing settings or allowing overlapping requests.

## Requirements

### Requirement: Retain a validated refresh interval
The application SHALL support a whole-second refresh interval from 1 through 1,000,000 inclusive, defaulting to 15 seconds. Version-one files and version-two files lacking the optional interval field SHALL load with that default without rewriting on open. Successful saves SHALL include the interval. Invalid types, fractions, zero, negative or excessive values SHALL fail explicitly without replacing the file. Saving this preference SHALL preserve all other configuration.

#### Scenario: Restart with older settings
- **WHEN** an older settings document without an interval is opened
- **THEN** monitoring uses 15 seconds and the original bytes remain unchanged until a successful save

#### Scenario: Invalid persisted interval
- **WHEN** the interval is outside the supported whole-second range
- **THEN** loading fails explicitly and the file remains unchanged

### Requirement: Edit the interval durably in Settings
Settings SHALL expose a keyboard-accessible whole-second interval editor with an explicit save action and explain the delay starts after refresh completion. Invalid input SHALL show a range error without a write or refresh. Save failure SHALL show a redacted retryable error and retain the committed configuration and schedule. A successful change SHALL persist before immediate fresh-revision refresh, preserve acknowledgements/activity/controller drafts and take effect on later automatic waits. Saving an unchanged value SHALL not write or refresh.

#### Scenario: Save and retry
- **WHEN** a valid interval cannot be saved
- **THEN** monitoring keeps the old interval and the draft remains available for retry

#### Scenario: Commit a new interval
- **WHEN** a valid changed interval saves successfully
- **THEN** the saved value survives restart and is published to monitoring before the next automatic wait
