## ADDED Requirements

### Requirement: Save and play custom build sounds

Settings SHALL save or clear a local WAV path for each of failed, still failing, fixed and succeeded. Existing settings SHALL default to no saved paths. Edits SHALL save atomically and require no extra Jenkins refresh. Sound enablement SHALL be available with banners disabled, and saved paths SHALL survive disabling sound. Preview SHALL remain available independently.

A fresh accepted batch SHALL play at most one configured WAV when sound is enabled. It SHALL choose the first eligible configured outcome in the order still failing, failed, fixed, succeeded. A regression with a raw unstable result SHALL use the failed choice only when unstable-as-failed classification is enabled. Muted, acknowledged, repeated and superseded activity SHALL stay silent. Custom sound SHALL use the bounded worker and SHALL work independently of banner authorization. Banners from a batch with custom sound SHALL be silent. For batches without a matching path, the existing system sound choice SHALL apply to banners. Playback failures SHALL be redacted and SHALL NOT replay or substitute another sound. Preference edits and Quit SHALL invalidate queued automatic sound.

#### Scenario: Multiple outcomes with banners disabled
- **WHEN** an accepted batch produces a fixed event and a still-failing event with saved sounds and sound is enabled
- **THEN** only the still-failing WAV is queued and no banner permission is requested

#### Scenario: Old configuration
- **WHEN** a user with desktop sound enabled has no saved WAV matching a new event
- **THEN** the banner retains its system sound

## MODIFIED Requirements

### Requirement: Preview a local WAV explicitly

Settings SHALL accept an absolute local WAV path, using a drive letter and root directory on Windows, and offer an explicit Preview WAV action. The application SHALL play one instance at a time off the event thread, bound the playback operation, and report success or redacted failure. Preview SHALL neither request nor depend on OS notification authorization. The path SHALL remain session-only. Preview SHALL NOT change automatic delivery preferences.

#### Scenario: Preview with notifications disabled

- **WHEN** the user explicitly previews a playable WAV with notifications disabled
- **THEN** the file plays once and the UI reports the operation result without Jenkins activity

#### Scenario: Preview fails

- **WHEN** the chosen file is invalid, unavailable, or exceeds the playback deadline
- **THEN** the UI reports a retryable failure without including the path in the error
