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
Journal read/write errors SHALL NOT prevent desktop startup or change the result of monitoring/window execution. A failed journal operation SHALL emit a fixed stderr warning without underlying error text. Documentation SHALL explain location, retention, deletion, absence of upload and the limits of incomplete-session evidence. About SHALL distinguish persistent lifecycle history from the memory-only clipboard report.

#### Scenario: Unwritable journal
- **WHEN** journal storage fails while desktop services and window can run
- **THEN** the application continues and reports only a fixed diagnostics warning
