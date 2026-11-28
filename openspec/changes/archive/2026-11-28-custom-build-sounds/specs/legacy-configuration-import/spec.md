## MODIFIED Requirements

### Requirement: Report compatibility differences
The candidate SHALL report certificate-bypass settings, invalid nonempty custom sound paths, sound-only delivery without a usable choice in the source format, and persisted acknowledgements. Both original formats SHALL retain supported absolute WAV paths without reading those files. Import SHALL replace saved sound choices only after explicit preference replacement. Paths from another supported platform SHALL be preserved for editing. Preview SHALL show the number of retained paths without displaying their values. Normal certificate validation SHALL apply, and Claim state and acknowledgements SHALL remain excluded.

#### Scenario: Original unsupported settings
- **WHEN** the source enables certificate bypass and custom sounds and contains acknowledged projects
- **THEN** the candidate reports applicable differences without enabling certificate bypass, reading sound files or acknowledging builds

#### Scenario: Retain legacy sounds
- **WHEN** a user imports legacy WAV paths with preference replacement selected
- **THEN** the saved sound choices retain valid paths and the import performs no playback
