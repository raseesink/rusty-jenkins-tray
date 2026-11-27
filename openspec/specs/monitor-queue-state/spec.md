# Monitor queue state


## Purpose

Show queued work and the reason Jenkins reports while preserving independent build status and queue cancellation rules.

## Requirements

### Requirement: Display fresh Jenkins queue observations

Both monitor layouts SHALL show when a healthy, current job snapshot has an observed queue item, even when its ID is missing or another build is running. The cue SHALL distinguish an item that Jenkins marks stuck and include any usable Jenkins reason as bounded plain text. Missing, stale, cancelled and failed-worker observations SHALL offer no current queue cue. Presentation SHALL preserve tray status and the existing queue cancellation admission rules.

#### Scenario: Job is running and queued
- **WHEN** Jenkins reports a running build and a queue item without an ID
- **THEN** the monitor shows both activities and the queue reason when available

#### Scenario: Queue metadata becomes stale
- **WHEN** the current report retains a queue item from an unsuccessful read
- **THEN** the row still indicates the failed read and omits the current queue cue

#### Scenario: Jenkins returns an unusable queue reason
- **WHEN** an observed queue item includes a reason other than a readable string
- **THEN** the app keeps the item identity and state and omits the reason
