# Project display names Specification

## Purpose

Let users show Jenkins friendly project names while retaining readable raw hierarchy and stable monitoring, credential and action identities.

## Requirements

### Requirement: Persist an optional presentation preference
Settings SHALL provide a keyboard-accessible default-off project display-name preference that persists before applying to the running desktop. Old version-one/version-two files SHALL default off without rewriting. Invalid/duplicate new field values SHALL fail explicitly without replacement. Failed or suspended writes SHALL preserve the committed value and report an error; no-op edits SHALL avoid persistence. Original JSON import SHALL retain the legacy flag in the candidate and apply it only when preference replacement is selected, without an unsupported-display-name notice.

#### Scenario: Restart and failed save
- **WHEN** the preference is saved, reloaded and subsequently cannot be changed because storage fails
- **THEN** the saved value remains authoritative in storage and the visible checkbox with an explicit error

### Requirement: Show friendly titles without losing raw hierarchy
When enabled, the monitor SHALL replace only the known raw leaf label with a trimmed nonempty job displayName of at most 512 Unicode scalar values containing no control characters. Folder components and slash-containing leaf/alias text SHALL be preserved as components. Raw hierarchy SHALL remain visible as secondary text when a distinct alias is used. Absent, blank, control-bearing, oversized or identical aliases SHALL use the raw title. Existing stale/error indicators SHALL remain; newer accepted metadata lacking an alias SHALL fall back to raw. Display names SHALL render as plain text.

#### Scenario: Nested job with a friendly leaf
- **WHEN** the preference is enabled and a nested job has a valid distinct displayName
- **THEN** its title includes the unchanged folder path and friendly leaf, and its raw hierarchy remains visible below

#### Scenario: Missing or invalid alias
- **WHEN** the snapshot lacks a usable displayName or the preference is off
- **THEN** the full raw path remains the title without an invented alias

### Requirement: Search and act on stable identity
Case-insensitive monitor search SHALL always match raw hierarchy, and SHALL also match friendly titles while enabled. Presentation-only edits SHALL immediately update labels/search without requesting a polling refresh, replacing accepted reports, clearing acknowledgement/activity state, invalidating alert delivery or altering pending action targets. Job URL keys, selections, credentials, browser/build requests and acknowledgement scope SHALL remain unchanged, even when aliases collide. Combinations with the local update-check preference SHALL retain the same isolation; other configuration edits SHALL retain existing publication behavior.

#### Scenario: Toggle without losing monitoring state
- **WHEN** the preference changes after a failed build is acknowledged
- **THEN** effective tray health, raw report, activity and polling revision remain, and current metadata is re-presented locally

#### Scenario: Search an alias and raw branch
- **WHEN** the preference is enabled and a query matches either an alias or raw branch path with different case
- **THEN** the matching URL-keyed job remains independently actionable
