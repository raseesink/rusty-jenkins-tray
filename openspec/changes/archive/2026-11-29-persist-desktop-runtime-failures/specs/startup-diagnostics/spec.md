## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Keep diagnostics failure nonfatal and explain retention

Journal read/write errors SHALL NOT prevent desktop startup or change the result of monitoring/window execution. A failed journal operation SHALL attempt to emit a fixed stderr warning without underlying error text. An unavailable stderr stream SHALL NOT change the launch result. Documentation SHALL explain location, retention, deletion, absence of upload and the limits of incomplete-session evidence. About SHALL distinguish persistent lifecycle history from the memory-only clipboard report.

#### Scenario: Unwritable journal
- **WHEN** journal storage fails while desktop services and window can run
- **THEN** the application continues and reports only a fixed diagnostics warning if stderr is writable

#### Scenario: Unwritable warning stream
- **WHEN** a journal failure occurs and stderr cannot accept the warning
- **THEN** the launch returns its original result
