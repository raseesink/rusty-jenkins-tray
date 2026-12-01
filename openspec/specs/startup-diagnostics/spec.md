# Startup diagnostics Specification

## Purpose

Preserve bounded local lifecycle evidence across restarts without retaining private Jenkins configuration or arbitrary failure text.

## Requirements

### Requirement: Persist admitted session lifecycle
After acquiring exclusive settings ownership, normal desktop launches SHALL append fixed observations for startup, services ready, and normal return or returned failure to a sidecar named by appending `.startup-journal` to the resolved settings filename. A prior unfinished startup or services-ready record SHALL cause a previous-session-incomplete observation on the next admitted launch, without claiming a crash cause. Duplicate launches and smoke launches SHALL NOT write this journal. Resolved settings filenames ending in `.startup-journal` (case-insensitive) SHALL be rejected before settings access to prevent overlapping settings and journal writers.

#### Scenario: Restart after interrupted session
- **WHEN** the previous admitted session ended without a terminal observation
- **THEN** the next admitted launch retains its prior observations and records previous session incomplete before its own startup

#### Scenario: Preparation or window failure
- **WHEN** an admitted launch returns an error during preparation or native window execution
- **THEN** it records a fixed session failed observation without the error text

#### Scenario: Journal used as settings
- **WHEN** a launch targets a journal filename directly or through a resolved alias
- **THEN** ownership admission rejects it before settings or journal mutation

### Requirement: Bound and sanitize persistent evidence
The journal SHALL retain at most the latest 64 ordered fixed-category observations and read at most 4097 bytes to validate a maximum 4096-byte history. Unknown, oversized or malformed history SHALL be replaced with a fixed history-reset observation. Writes SHALL replace the complete journal atomically. Journal construction SHALL accept no arbitrary text, configuration values, paths, credentials or network payloads. Nonregular journal destinations SHALL be rejected without modifying their targets.

#### Scenario: Corrupt or private input
- **WHEN** existing history contains unknown or invalid data, or exceeds 4096 bytes
- **THEN** new history contains only the reset observation and new fixed lifecycle observations

#### Scenario: Retention overflow
- **WHEN** lifecycle history exceeds 64 entries
- **THEN** only the latest 64 remain in order

### Requirement: Keep diagnostics failure nonfatal and explain retention

Journal read/write errors SHALL NOT prevent desktop startup or change the result of monitoring/window execution. A failed journal operation SHALL attempt to emit a fixed stderr warning without underlying error text. An unavailable stderr stream SHALL NOT change the launch result. Documentation SHALL explain location, retention, deletion, absence of upload and the limits of incomplete-session evidence. About SHALL distinguish persistent lifecycle history from the memory-only clipboard report.

#### Scenario: Unwritable journal
- **WHEN** journal storage fails while desktop services and window can run
- **THEN** the application continues and reports only a fixed diagnostics warning if stderr is writable

#### Scenario: Unwritable warning stream
- **WHEN** a journal failure occurs and stderr cannot accept the warning
- **THEN** the launch returns its original result

### Requirement: Retain terminal desktop service failures

An admitted native session SHALL persist fixed observations for its first terminal worker failure and first terminal tray failure using the existing bounded journal. Runtime writes SHALL execute off the desktop event thread and accepted records SHALL be drained before the terminal session observation and settings ownership release. Runtime observations SHALL contain only their fixed category. Smoke sessions SHALL leave persistent history untouched.

#### Scenario: A service fails during a session

- **WHEN** the admitted desktop detects a terminal worker or tray failure
- **THEN** the corresponding category is recorded during the session without blocking the desktop on filesystem access, and repeated frames do not duplicate it

#### Scenario: Restart after a runtime failure without a terminal session record

- **WHEN** the last persisted record is a worker or tray failure
- **THEN** the next launch records the previous session as incomplete before its own startup

#### Scenario: Finish with runtime failures still queued

- **WHEN** native execution returns after accepting runtime observations
- **THEN** the terminal session observation follows the accepted runtime observations and preserves the launch result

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
