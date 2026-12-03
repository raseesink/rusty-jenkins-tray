# Monitor build history order

## Purpose

Help users find recently built, successful or failed jobs in a grouped Jenkins monitor.

## Requirements

### Requirement: Sort grouped jobs using observed build dates

Detailed and Compact SHALL provide a keyboard-operable session selector for default order, latest build, latest success and latest failure. Each date sort SHALL order the matching rows newest first within each controller in these layouts, using the corresponding observed Jenkins timestamp. Missing or unrepresentable timestamps SHALL follow dated rows, and equal keys SHALL preserve default order. Sorting SHALL keep the current search, report, job action identities and tray state and SHALL cause no refresh or saved setting change.

#### Scenario: Compare timestamps within groups
- **WHEN** the user selects a build history sort
- **THEN** dates determine the row order within each controller and stale snapshots retain their visible stale cue

#### Scenario: Restore the default order
- **WHEN** the user selects the default order
- **THEN** the current matching rows return to their usual order without a new poll

#### Scenario: Explain the order in Compact view
- **WHEN** a build history sort is active in Compact view
- **THEN** each row shows the corresponding UTC date or its unavailability without opening the job controls
