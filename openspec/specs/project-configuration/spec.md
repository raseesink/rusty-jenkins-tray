# Project configuration Specification

## Purpose

Retain validated Jenkins server settings and independent monitoring selections across application restarts.

## Requirements

### Requirement: Manage multiple controllers
Configuration SHALL add, edit and remove HTTP(S) controller endpoints with display names. Endpoints SHALL follow the read client's URL policy and normalize to directory URLs. Duplicate normalized endpoints SHALL be rejected. Editing an endpoint SHALL retain its selected relative job paths; editing a label SHALL preserve all selections. Invalid edits and unknown-server operations SHALL leave configuration unchanged.

#### Scenario: Endpoint relocation
- **WHEN** a configured controller changes from one origin/context directory to another
- **THEN** selected relative job paths and hierarchical labels remain associated with that controller at the new endpoint

#### Scenario: Duplicate edit
- **WHEN** an edit would collide with another configured controller
- **THEN** the edit fails without removing either controller or its selections

### Requirement: Retain per-controller project selection
Configuration SHALL support selecting/unselecting supplied discovered jobs individually or in batches, selecting all discovered jobs, and clearing all choices for one controller. Selections SHALL be keyed by normalized relative directory path with name components preserved, including slashes embedded within a branch name. Other controllers and previously selected jobs not in a supplied batch SHALL be unaffected.

#### Scenario: Independent selection and clear
- **WHEN** all discovered jobs are selected for two controllers and one controller's choices are cleared
- **THEN** only that controller becomes unselected

### Requirement: Validate selection transactions
Every selected/unselected job URL SHALL be below the configured controller's origin/context and SHALL NOT equal the controller itself. Name paths SHALL contain at least one component, and every component SHALL be nonempty. A batch containing an invalid job SHALL fail without applying any of that batch's changes.

#### Scenario: Invalid job in a batch
- **WHEN** a batch includes a valid job followed by an out-of-context job or empty name path
- **THEN** the existing selection is retained unchanged

### Requirement: Persist versioned non-secret settings
The store SHALL load version-one JSON with default notification preferences and version-two JSON with explicit validated preferences, write version two after successful updates, initialize an empty configuration only for a missing file, and validate all controller/selection data when loading. Malformed JSON, unknown fields, unsupported versions and invalid semantic data SHALL fail explicitly without replacing the input file. The format SHALL have no password/token field and SHALL reject credentials, queries and fragments in endpoints/job URLs.

#### Scenario: Restart
- **WHEN** multiple controllers and selections have been saved and a fresh store opens the file
- **THEN** the same normalized settings and choices are restored

#### Scenario: Unsupported document
- **WHEN** a malformed, secret-bearing, unsupported-version or semantically invalid document is loaded
- **THEN** loading fails and the original bytes remain unchanged

### Requirement: Publish settings atomically
Each successful store update SHALL write a complete versioned document using atomic replacement in the destination directory and publish the new in-memory state only after saving succeeds. Missing parent directories SHALL be created. Rejected mutations and failed writes SHALL return explicit redacted errors and leave in-memory state unchanged. Failures before replacement SHALL preserve existing file bytes; readers SHALL see a complete old or new document, never a partially truncated file.

#### Scenario: Failed update
- **WHEN** a mutation fails or the destination cannot be replaced
- **THEN** the store reports failure and retains its prior in-memory configuration
