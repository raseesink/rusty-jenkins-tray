# Automatic update preference

## Purpose

Give users durable control over automatic release checks without disabling explicit manual checks or changing Jenkins monitoring.

## Requirements

### Requirement: Retain automatic check preference
Settings SHALL retain a boolean automatic_update_checks preference, defaulting to true. Version-one files and version-two files lacking the optional field SHALL load that default without rewriting on open. Successful saves SHALL include the preference and preserve other configuration. Invalid types, nulls and duplicates SHALL fail explicitly without rewriting the source.

#### Scenario: Restart with disabled automatic checks
- **WHEN** saved settings specify false and the application restarts with a configured feed
- **THEN** no startup or hourly update check begins until automatic checks are enabled, while manual checking remains available

### Requirement: Edit automatic checks durably
Settings SHALL expose a keyboard-accessible Automatically check for updates checkbox that persists before publishing the changed policy. Save failure SHALL show a fixed retryable error and retain the committed checkbox and service policy. Unchanged saves SHALL not write. A change solely to this preference SHALL not refresh Jenkins, invalidate pending alerts, reset acknowledgements/activity or alter server/credential drafts. About SHALL describe whether automatic checks are enabled or disabled. Unconfigured builds SHALL retain that explanation separately from publisher configuration availability.

#### Scenario: Persistence failure
- **WHEN** a checkbox change cannot be committed
- **THEN** the previous checkbox and automatic schedule remain effective and an explicit error allows retry

#### Scenario: Manual check while disabled
- **WHEN** the user explicitly requests a manual check with automatic checks disabled
- **THEN** the request uses the existing single worker slot without enabling future automatic checks
