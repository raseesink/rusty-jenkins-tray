## MODIFIED Requirements

### Requirement: Schedule and coalesce refreshes
The worker SHALL refresh immediately on startup and automatically the configured interval (15 seconds by default) after the preceding batch completes, using monotonic time. Manual refresh SHALL wake the worker immediately when idle. Requests queued during a batch SHALL coalesce to the latest configuration for one subsequent batch. A worker SHALL execute no overlapping batches. Each report SHALL carry the request ID associated with its selection; automatic repeats SHALL retain that ID.

#### Scenario: Slow refresh
- **WHEN** a batch takes longer than 15 seconds
- **THEN** the next automatic batch starts the configured interval after completion, without overlapping it

#### Scenario: Changed selection during refresh
- **WHEN** multiple manual/configuration refreshes arrive during an active batch
- **THEN** its report retains the old request ID and the follow-up batch uses only the latest queued selection and request ID

#### Scenario: Interval changes while waiting
- **WHEN** the user saves a new interval while the worker is idle
- **THEN** an immediate refresh wakes the worker and subsequent waits use the committed interval without overlapping batches
