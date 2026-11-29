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

### Requirement: Show the latest running-build estimate on the card
A job card SHALL show estimated time remaining, the estimate boundary, or time over the estimate for a freshly observed, explicitly running last build with a usable scheduling timestamp and positive estimate. The calculation SHALL use the accepted batch completion time and SHALL stay fixed between polling results. The label SHALL remain readable near the build number and indicate that it comes from an estimate. Stale, cancelled, completed and unconfirmed observations SHALL omit the label. Missing or future timestamps SHALL omit the label. The computation SHALL handle the complete supported numeric range and SHALL preserve raw job state, build actions and existing detail values.

#### Scenario: Running build has timing information
- **WHEN** an accepted batch reports an explicitly running build with a timestamp and positive estimate
- **THEN** the card shows the remaining or overrun duration based on the batch completion time

#### Scenario: Previously running build can no longer be estimated
- **WHEN** that observation becomes stale, cancelled, completed, or lacks usable timing
- **THEN** the estimate disappears and existing build details and error cues remain available

### Requirement: Show Jenkins-reported names for history builds

The job snapshot request SHALL include Jenkins-reported culprit names for its last successful and last failed build references. Expanded Build details SHALL show available names with the corresponding build outcome and number. Missing, null or render-empty names SHALL leave the existing history summary available. Names SHALL follow the existing text safety, deduplication and rendering bounds. Opening the disclosure SHALL use the current accepted snapshot, including the saved-snapshot warning when stale, and SHALL issue no extra request.

#### Scenario: Latest build and last failure have different names

- **WHEN** a later build and the last failed build report different culprit names
- **THEN** expanded details show each name with its own build and outcome

#### Scenario: History reference has no names

- **WHEN** Jenkins supplies a history build number and timestamp with absent or empty culprit metadata
- **THEN** the monitor retains that history summary and displays only names supplied for other builds
