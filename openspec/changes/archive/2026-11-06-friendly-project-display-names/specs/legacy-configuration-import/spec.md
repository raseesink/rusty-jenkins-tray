## MODIFIED Requirements

### Requirement: Decode original settings without side effects
The import API SHALL decode original Jenkins Tray JSON, including an optional UTF-8 BOM, into an independent candidate containing normalized controllers, labels, selected relative job URLs and original project names. It SHALL preserve supported refresh, automatic-update, project display-name and native alert preferences, using original defaults for omitted preferences. It SHALL perform no file, vault, OS or network mutations. Original Claim integration state SHALL be ignored.

#### Scenario: Nested project and older settings
- **WHEN** an original file contains multiple controllers, a nested selected job and omitted optional preferences
- **THEN** the candidate retains controller/project identity, keeps each known project name as one component and supplies original defaults

### Requirement: Report compatibility differences
The candidate SHALL expose fixed notices for certificate-bypass settings identifying affected controllers, nonempty custom sound paths, enabled unstable-notification policy, window-icon preferences, sound-only delivery and persisted acknowledgements. Sound-only legacy settings SHALL retain both stored switches and report that Rust sounds require enabled desktop alerts, without silently enabling alerts. It SHALL retain normal certificate validation and SHALL NOT import file paths, Claim state or acknowledgements into active runtime policy.

#### Scenario: Original unsupported settings
- **WHEN** the source enables certificate bypass and custom sounds and contains acknowledged projects
- **THEN** the candidate reports those differences without enabling certificate bypass, reading sound files or acknowledging builds
