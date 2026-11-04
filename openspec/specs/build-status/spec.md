# Build status Specification

## Purpose

Provide consistent build health and activity state to the tray and project list on macOS and Windows.

## Requirements

### Requirement: Interpret Jenkins build results
The system SHALL recognize SUCCESS, FAILURE, UNSTABLE, ABORTED, and NOT_BUILT without ASCII case sensitivity. Missing, empty, and unrecognized results SHALL be unknown. NOT_BUILT SHALL be indeterminate. Disabled state SHALL be supplied separately by job metadata.

#### Scenario: Completed results
- **WHEN** Jenkins reports each recognized result, including mixed case
- **THEN** the corresponding successful, failed, unstable, aborted, or indeterminate status is returned

#### Scenario: Missing or future result
- **WHEN** a result is missing, empty, or unrecognized
- **THEN** status is unknown without an error

### Requirement: Aggregate monitored status
The system SHALL return the greatest severity among supplied monitored jobs using unknown < disabled < aborted < successful < indeterminate < unstable < failed, matching the original. Aggregation SHALL be independent of job order. An empty input SHALL return unknown with no activity flags.

#### Scenario: Mixed server health
- **WHEN** successful, indeterminate, unstable, and failed jobs from multiple servers are supplied
- **THEN** the aggregate status is failed regardless of ordering

#### Scenario: No monitored jobs
- **WHEN** the input is empty
- **THEN** aggregate status is unknown and building and stuck are false

### Requirement: Preserve independent activity
The system SHALL aggregate building and stuck flags independently with logical OR, preserving worst-result severity. A stuck flag SHALL remain observable even when no building flag is supplied.

#### Scenario: Building successful job and failed idle job
- **WHEN** a successful job is building and another idle job failed
- **THEN** aggregate status is failed and building is true

#### Scenario: Stuck job
- **WHEN** any supplied job is stuck
- **THEN** aggregate stuck is true independently of the worst result and building flag
