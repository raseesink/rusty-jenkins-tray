# Legacy configuration import Specification

## Purpose

Prepare validated migration candidates from original Jenkins Tray configuration files while keeping secrets protected and compatibility differences explicit before any persistence.

## Requirements

### Requirement: Decode original settings without side effects
The import API SHALL decode original Jenkins Tray JSON, including an optional UTF-8 BOM, into an independent candidate containing normalized controllers, labels, selected relative job URLs and original project names. It SHALL preserve supported refresh, automatic-update, project display-name, window-icon, unstable-notification and native alert preferences, using original defaults for omitted preferences. It SHALL perform no file, vault, OS or network mutations. Original Claim integration state SHALL be ignored.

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
The JSON decoder SHALL reject inputs over 4 MiB, more than 128 controllers or more than 4096 total projects, malformed JSON, unknown or duplicate fields, invalid preference types/intervals, invalid endpoints, unsafe or out-of-context project URLs, empty names and duplicate normalized controller/project identities. It SHALL never return a partial candidate or silently truncate data. Loading the Rust versioned settings format through this legacy API SHALL fail.

#### Scenario: Invalid project after valid data
- **WHEN** an otherwise valid original file contains an invalid, duplicate or out-of-context project
- **THEN** no candidate is returned and existing settings are unaffected

#### Scenario: Oversized import
- **WHEN** any document/controller/project count limit is exceeded
- **THEN** decoding fails explicitly without returning a truncated candidate

### Requirement: Report compatibility differences
The candidate SHALL report certificate-bypass settings, invalid nonempty custom sound paths, sound-only delivery without a usable choice in the source format, and persisted acknowledgements. Both original formats SHALL retain supported absolute WAV paths without reading those files. Import SHALL replace saved sound choices only after explicit preference replacement. Paths from another supported platform SHALL be preserved for editing. Preview SHALL show the number of retained paths without displaying their values. Normal certificate validation SHALL apply, and Claim state and acknowledgements SHALL remain excluded.

#### Scenario: Original unsupported settings
- **WHEN** the source enables certificate bypass and custom sounds and contains acknowledged projects
- **THEN** the candidate reports applicable differences without enabling certificate bypass, reading sound files or acknowledging builds

#### Scenario: Retain legacy sounds
- **WHEN** a user imports legacy WAV paths with preference replacement selected
- **THEN** the saved sound choices retain valid paths and the import performs no playback

### Requirement: Decode original indexed properties
An explicit properties decoder SHALL accept UTF-8 with optional BOM and CR/LF/CRLF line endings, blank lines and column-zero # comments. It SHALL split at the first equals sign, trim key/value and retain later equals, backslashes and inline # literally without escape/continuation processing. Missing equals and invalid UTF-8 SHALL fail. Repeated keys SHALL use their last definition with a fixed count-only override notice; unused keys SHALL produce a count-only ignored-properties notice. Key/value text SHALL NOT appear in notices, Debug or errors. Claim state SHALL be consumed and ignored as excluded.

#### Scenario: Original parser semantics
- **WHEN** a properties file contains comments, whitespace, repeated definitions and values containing equals/backslashes
- **THEN** effective original values are retained with explicit override/unused counts and no secret text in diagnostics

### Requirement: Validate properties mappings and defaults
Properties SHALL map servers.count, projects.count, servers[index].url/displayName/ignoreUntrustedCertificate/username/passwordBase64, projects[index].server/name/url, sounds.Failed/Fixed/StillFailing/Succeeded/TreatUnstableAsFailed and general.RefreshTimeInSeconds/UpdateMainWindowIcon into the shared validated candidate. Counts SHALL default zero, remain nonnegative signed-32-bit integers, and obey the same 4 MiB/128-controller/4096-project bounds. Required fields and valid server references SHALL be enforced. Only true/1/yes SHALL mean true case-insensitively; other present boolean strings SHALL mean false, while missing values SHALL use the original field defaults. Default refresh SHALL be 15 seconds, update checks enabled, display names/native alerts/sound disabled and window-icon/unstable policy enabled. Shared URL, identity, name, interval and protected credential validation SHALL apply atomically. A present username SHALL require passwordBase64; interior ASCII space/tab in Base64 SHALL be accepted like the original decoder. Invalid secrets SHALL never silently become anonymous access.

#### Scenario: Older source migration
- **WHEN** a bounded original properties file contains two servers, nested projects and Base64 credentials
- **THEN** a complete candidate preserves their normalized identities, known labels and protected credentials without persistence side effects

#### Scenario: Invalid counts or references
- **WHEN** counts overflow, exceed limits, are negative, omit required indexed fields or projects refer to an absent server
- **THEN** the entire candidate is rejected with a fixed error category

#### Scenario: Original defaults
- **WHEN** a properties source omits optional preferences, including an explicitly selected empty source
- **THEN** original properties-loader defaults are retained and unsupported enabled preferences appear as compatibility notices rather than being silently applied

### Requirement: Import the unstable notification choice

The original JSON and indexed properties decoders SHALL preserve their unstable-notification boolean and its format-specific default. The desktop import preview SHALL display the choice. Import SHALL replace the current value only when preference replacement is explicitly selected and the import succeeds. The import SHALL preserve local activity recording and event mute choices.

#### Scenario: Replace preferences from a legacy configuration
- **WHEN** a confirmed legacy import enables unstable classification and the user chooses preference replacement
- **THEN** the saved configuration uses the imported choice and retains the local master and per-event filters
