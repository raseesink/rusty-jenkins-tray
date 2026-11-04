# Build notification policy Specification

## Purpose

Turn fresh selected-job snapshots into distinct build activity events and let users acknowledge problems without hiding monitoring uncertainty.

## Requirements

### Requirement: Emit distinct build activity
The first fresh observation of each selected job SHALL seed history silently. Later observations SHALL emit at most one start and one completion per build number. Older build numbers, repeated snapshots, missing build details, stale reads and cancelled batches SHALL NOT emit activity. Starting a build SHALL preserve the preceding completed result for subsequent transition classification.

#### Scenario: Build completes between polls
- **WHEN** a previously observed job has a newer completed build without an observed start
- **THEN** a completion event is emitted once without inventing a start event

### Requirement: Classify and filter notifications
Completion events SHALL distinguish successful, regressed, fixed, improved, still failing, still unstable and aborted builds. Failure after failure SHALL be still failing; unstable after failure SHALL be improved; success after failure or unstable SHALL be fixed; unstable after unstable SHALL be still unstable; other failure/unstable results SHALL be regressed. Unknown/not-built results SHALL NOT invent completion events. Events SHALL retain controller/job identity, hierarchical labels, build number and result. Master disable and per-kind muting SHALL suppress delivery without pausing history.

#### Scenario: Muted completion
- **WHEN** a build completes while notifications are disabled and the same snapshot is read after re-enabling
- **THEN** no delayed notification is emitted for that already observed completion

### Requirement: Acknowledge build or project
Users SHALL be able to acknowledge a fresh completed failed, unstable or aborted build, clear it, or acknowledge an entire currently selected project for the session. Build acknowledgement SHALL expire on the next different build or result; project acknowledgement SHALL survive subsequent builds until cleared. Acknowledgement SHALL suppress matching notifications and normalize fresh tray health to successful. Build acknowledgement SHALL retain independent ongoing/stuck activity; project acknowledgement SHALL clear activity. Raw snapshots SHALL remain unchanged.

#### Scenario: New failed build after acknowledgement
- **WHEN** a user acknowledges a failed build and a newer failed build completes
- **THEN** the new failure is visible in the tray and may emit a still-failing event

### Requirement: Retain uncertainty and isolate selections
Errors and cancelled state SHALL never be hidden by acknowledgement and SHALL NOT advance build history. Deselected keys SHALL lose history and acknowledgements; reselected jobs SHALL start with a silent baseline. Controllers with the same relative job path SHALL remain independent. Effective tray aggregation SHALL retain the existing result ordering and independent activity flags.

#### Scenario: Acknowledged job becomes unreachable
- **WHEN** an acknowledged project fails to refresh
- **THEN** its stale severity remains visible and its preserved snapshot cannot create a new build event
