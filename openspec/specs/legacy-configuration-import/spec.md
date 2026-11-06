# Legacy configuration import Specification

## Purpose

Prepare validated migration candidates from original Jenkins Tray JSON while keeping secrets protected and compatibility differences explicit before any persistence.

## Requirements

### Requirement: Decode original settings without side effects
The import API SHALL decode original Jenkins Tray JSON, including an optional UTF-8 BOM, into an independent candidate containing normalized controllers, labels, selected relative job URLs and original project names. It SHALL preserve supported refresh, automatic-update, project display-name and native alert preferences, using original defaults for omitted preferences. It SHALL perform no file, vault, OS or network mutations. Original Claim integration state SHALL be ignored.

#### Scenario: Nested project and older settings
- **WHEN** an original file contains multiple controllers, a nested selected job and omitted optional preferences
- **THEN** the candidate retains controller/project identity, keeps each known project name as one component and supplies original defaults

### Requirement: Preserve protected migration secrets
The candidate SHALL retain original Base64 controller credentials and per-project token/cause as validated protected secret values separate from non-secret configuration. Decoder-owned secret fields and explicit decoded buffers SHALL be cleared on drop. Candidate Debug and returned errors SHALL omit input values. Malformed or unsupported secrets SHALL reject the whole candidate rather than implying anonymous access or silently dropping options.

#### Scenario: Credentials and build options
- **WHEN** valid original credentials and project build token/cause are supplied
- **THEN** the candidate retains them separately for later explicit vault persistence and non-secret configuration contains neither

#### Scenario: Secret failure
- **WHEN** a password has malformed Base64 or UTF-8, or credentials/options fail current validation
- **THEN** decoding returns a fixed error category without a partial candidate or secret-bearing message

### Requirement: Validate bounded import transactions
The decoder SHALL reject inputs over 4 MiB, more than 128 controllers or more than 4096 total projects, malformed JSON, unknown or duplicate fields, invalid preference types/intervals, invalid endpoints, unsafe or out-of-context project URLs, empty names and duplicate normalized controller/project identities. It SHALL never return a partial candidate or silently truncate data. Loading the Rust versioned settings format through this legacy API SHALL fail.

#### Scenario: Invalid project after valid data
- **WHEN** an otherwise valid original file contains an invalid, duplicate or out-of-context project
- **THEN** no candidate is returned and existing settings are unaffected

#### Scenario: Oversized import
- **WHEN** any document/controller/project count limit is exceeded
- **THEN** decoding fails explicitly without returning a truncated candidate

### Requirement: Report compatibility differences
The candidate SHALL expose fixed notices for certificate-bypass settings identifying affected controllers, nonempty custom sound paths, enabled unstable-notification policy, window-icon preferences, sound-only delivery and persisted acknowledgements. Sound-only legacy settings SHALL retain both stored switches and report that Rust sounds require enabled desktop alerts, without silently enabling alerts. It SHALL retain normal certificate validation and SHALL NOT import file paths, Claim state or acknowledgements into active runtime policy.

#### Scenario: Original unsupported settings
- **WHEN** the source enables certificate bypass and custom sounds and contains acknowledged projects
- **THEN** the candidate reports those differences without enabling certificate bypass, reading sound files or acknowledging builds
