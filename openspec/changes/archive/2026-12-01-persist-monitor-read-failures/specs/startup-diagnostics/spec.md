## ADDED Requirements

### Requirement: Retain monitoring read failure observations

An admitted normal desktop session SHALL submit a fixed `monitoring read failed` observation when a current-revision, non-cancelled monitoring report contains one or more failed reads. Repeated failing reports SHALL coalesce until a current-revision, non-cancelled and nonempty report completes with every read successful. Cancelled, obsolete and empty reports SHALL neither submit evidence nor clear this coalescing state. The observation SHALL contain only the fixed category and SHALL use the bounded journal and background writer. At most one such observation SHALL wait for a busy writer. Additional failure observations while that one is waiting SHALL coalesce into the pending record. Success SHALL leave pending evidence intact. This SHALL preserve the admission and ordering of terminal service observations. Smoke launches SHALL leave persistent history untouched.

The journal SHALL preserve existing fixed records on upgrade. A journal ending with the monitoring read failure category SHALL identify the previous session as incomplete on the next admitted launch. Documentation SHALL explain the new category and its coalescing, and About SHALL identify the scope of the persistent history alongside the memory-only report.

#### Scenario: An accepted report fails repeatedly and then recovers

- **WHEN** accepted batches contain a failed read until an accepted nonempty batch completes successfully, followed by another accepted batch containing a failed read
- **THEN** the journal records one fixed observation for the first run of failures and is eligible to record another for the later run

#### Scenario: Results are unavailable or no jobs are selected

- **WHEN** an obsolete report, a cancelled report, or a report with no selected jobs arrives
- **THEN** it neither adds a monitoring read failure observation nor re-enables logging of repeated failures

#### Scenario: Background storage is busy

- **WHEN** failures and successful batches alternate while a failure observation already waits for the writer
- **THEN** the desktop continues accepting reports without waiting for storage, the pending observation survives success, and further pending monitoring read failure observations coalesce

#### Scenario: Upgrade and restart after an interrupted session

- **WHEN** an admitted launch reads earlier lifecycle records or history ending in a monitoring read failure observation
- **THEN** earlier valid records are preserved and a tail monitoring read failure identifies an incomplete session
