## ADDED Requirements

### Requirement: Import the unstable notification choice

The original JSON and indexed properties decoders SHALL preserve their unstable-notification boolean and its format-specific default. The desktop import preview SHALL display the choice. Import SHALL replace the current value only when preference replacement is explicitly selected and the import succeeds. The import SHALL preserve local activity recording and event mute choices.

#### Scenario: Replace preferences from a legacy configuration
- **WHEN** a confirmed legacy import enables unstable classification and the user chooses preference replacement
- **THEN** the saved configuration uses the imported choice and retains the local master and per-event filters

## MODIFIED Requirements

### Requirement: Decode original settings without side effects
The import API SHALL decode original Jenkins Tray JSON, including an optional UTF-8 BOM, into an independent candidate containing normalized controllers, labels, selected relative job URLs and original project names. It SHALL preserve supported refresh, automatic-update, project display-name, window-icon, unstable-notification and native alert preferences, using original defaults for omitted preferences. It SHALL perform no file, vault, OS or network mutations. Original Claim integration state SHALL be ignored.

#### Scenario: Nested project and older settings
- **WHEN** an original file contains multiple controllers, a nested selected job and omitted optional preferences
- **THEN** the candidate retains controller/project identity, keeps each known project name as one component and supplies original defaults

### Requirement: Report compatibility differences
The candidate SHALL expose fixed notices for certificate-bypass settings identifying affected controllers, nonempty custom sound paths, sound-only delivery and persisted acknowledgements. Sound-only legacy settings SHALL retain both stored switches and report that Rust sounds require enabled desktop alerts, without silently enabling alerts. It SHALL retain normal certificate validation and SHALL NOT import file paths, Claim state or acknowledgements into active runtime policy.

#### Scenario: Original unsupported settings
- **WHEN** the source enables certificate bypass and custom sounds and contains acknowledged projects
- **THEN** the candidate reports those differences without enabling certificate bypass, reading sound files or acknowledging builds
