# Job build details

## Purpose

Help users investigate monitored builds with readable history, timing and provenance while preserving the monitor's compact grouped layout.

## Requirements

### Requirement: Show build history at a glance
Each job card SHALL show the last successful and last failed build numbers and their UTC scheduling timestamps when available. Missing references/times SHALL have explicit unavailable states, never fabricated history. Expanding details SHALL require no extra Jenkins request. Status tooltips SHALL summarize the same bounded last-build details.

#### Scenario: Inspect recent history
- **WHEN** a snapshot contains last successful build 40 and last failed build 42
- **THEN** both numbers and supplied UTC timestamps are visible on the card

### Requirement: Provide expandable investigation details
A keyboard-accessible Build details section SHALL show the observed last build number, result or running state, UTC scheduling timestamp, reported duration, positive estimate, description, causes and Jenkins-reported culprit names. Cause description SHALL take precedence, with user/upstream identity fallback where supplied. Duplicate/empty causes and names SHALL not repeat. Missing snapshot/build/metadata SHALL be explicit. Stale retained snapshots SHALL remain inspectable with a clear saved-snapshot warning, without presenting a failed refresh as fresh data. Acknowledgement SHALL NOT alter raw detail values.

#### Scenario: Running build
- **WHEN** the last build is running, has a duration of zero and a missing or nonpositive estimate
- **THEN** details say Running, preserve the reported zero duration and show the estimate as unavailable

#### Scenario: Failed refresh
- **WHEN** a fresh read fails but the last snapshot remains available
- **THEN** its build details remain readable and are marked as a saved snapshot

### Requirement: Render metadata safely and within bounds
Server text SHALL be rendered literally without executing HTML, opening payload URLs or interpreting markup. Description rendering SHALL be bounded to 2000 characters; cause/name entries SHALL be bounded to 256 characters and each list to 10 distinct entries, with an explicit truncation indication. Control characters SHALL be replaced with spaces. UTC formatting SHALL handle zero and out-of-range timestamps without panic. Durations SHALL use millisecond units below one second and whole seconds/minutes/hours/days otherwise, without overflow for any u64 millisecond value. Bounded text SHALL preserve Unicode boundaries.

#### Scenario: Large description and unusual text
- **WHEN** a description contains markup, controls and more than 2000 Unicode characters
- **THEN** the UI displays literal bounded text, replaces controls and indicates truncation without executing markup
