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
