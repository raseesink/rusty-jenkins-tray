## ADDED Requirements

### Requirement: Preview a local WAV explicitly

Settings SHALL accept an absolute local WAV path, using a drive letter and root directory on Windows, and offer an explicit Preview WAV action. The application SHALL play one instance at a time off the event thread, bound the playback operation, and report success or redacted failure. Preview SHALL neither request nor depend on OS notification authorization. The path SHALL remain session-only. Automatic alert delivery SHALL continue using its current settings.

#### Scenario: Preview with notifications disabled

- **WHEN** the user explicitly previews a playable WAV with notifications disabled
- **THEN** the file plays once and the UI reports the operation result without Jenkins activity

#### Scenario: Preview fails

- **WHEN** the chosen file is invalid, unavailable, or exceeds the playback deadline
- **THEN** the UI reports a retryable failure without including the path in the error
