# Selected job polling Specification

## Purpose

Refresh saved monitoring selections in the background and expose current, stale or cancelled build state for desktop and tray consumers.

## Requirements

### Requirement: Refresh selected jobs
Each batch SHALL read only saved selections, retaining controller identity, relative job path and hierarchical labels. The production source SHALL use the credential vault's client bridge, reusing one client or client-setup failure per controller within a batch and reloading on the next batch. Deselected jobs/controllers SHALL disappear from the next report. One job's failure SHALL NOT prevent other selected jobs from refreshing.

#### Scenario: Credential rotation
- **WHEN** a credential changes between refresh batches
- **THEN** the next batch uses the new credential rather than a cached previous pair

### Requirement: Preserve stale snapshots honestly
Reports SHALL retain the last successful snapshot and success timestamp when a read fails, while exposing the redacted client/read error. Error state SHALL be stale, with no inherited building/stuck activity. Its tray severity SHALL be at least indeterminate, retaining a worse known failed/unstable result. A successful subsequent read SHALL clear the error. An empty selection SHALL aggregate to unknown without activity.

#### Scenario: Successful job becomes unreachable
- **WHEN** a previous successful job fails to refresh
- **THEN** its old details remain available, its error is explicit, and its tray contribution is indeterminate rather than successful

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

### Requirement: Cancel and stop cooperatively
Cancellation SHALL stop further job requests and discard all results from the interrupted batch, preserving prior snapshots for still-selected jobs and marking the report cancelled/stale. Cancellation while idle SHALL NOT cancel the next batch. Shutdown SHALL wake an idle worker, stop further requests, suppress an interrupted report and join the worker. Repeated shutdown SHALL succeed; refresh after closure and worker panics SHALL produce explicit worker errors.

#### Scenario: Cancel in-flight read
- **WHEN** cancellation occurs during a blocking read
- **THEN** the read is allowed to finish but its batch results are discarded, no later job is fetched, and a cancelled report is emitted

#### Scenario: Application shutdown
- **WHEN** shutdown is requested during an idle wait or active read
- **THEN** the worker exits without starting another batch and can be joined
