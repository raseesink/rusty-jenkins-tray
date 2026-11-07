# Status window icon Specification

## Purpose

Retain the original optional status cue in the native window icon while preserving independent tray behavior and supported platform presentation limits.

## Requirements

### Requirement: Persist explicit window icon preference
Configuration SHALL retain a default-off status-window-icon boolean. Existing Rust settings SHALL load without rewriting and default off when the field is absent. Explicit changes SHALL save atomically and survive restart; malformed values SHALL fail without overwriting input. Settings SHALL provide an immediate-save Presentation checkbox with rollback and a nearby redacted error on save failure. Preference-only edits SHALL NOT refresh Jenkins, reset activity/acknowledgements or invalidate queued alerts.

#### Scenario: Save fails
- **WHEN** the user changes the checkbox but persistence fails
- **THEN** committed settings and the effective window icon remain unchanged and Settings reports the error

#### Scenario: Older Rust settings
- **WHEN** a settings file omits the new field
- **THEN** it opens unchanged with status-window-icon mirroring disabled

### Requirement: Mirror effective status independently
When enabled, the desktop SHALL request a native window icon matching its effective acknowledgement-aware tray health, activity and animation phase. When disabled it SHALL restore the platform default window icon. It SHALL avoid repeating identical state/phase commands and update independently of tray installation success. Settings/About navigation and hidden windows SHALL retain the policy; shutdown SHALL not create new icon work. Native window-icon behavior SHALL be described as platform-dependent and SHALL NOT claim macOS Dock icon mutation.

#### Scenario: Tray adapter fails
- **WHEN** the tray adapter fails while window-icon mirroring is enabled
- **THEN** the desktop still requests the correct window icon and retains existing tray-failure recovery behavior

#### Scenario: Disable during activity
- **WHEN** mirroring is disabled while a build animates
- **THEN** the next desktop tick restores the default icon and later animation phases do not issue more window-icon commands until enabled again

### Requirement: Preserve supported legacy icon choices
Original JSON and indexed-properties imports SHALL retain their explicit window-icon booleans and original omitted defaults (JSON false, properties true). Import preview SHALL show the candidate value. Applying imported preferences SHALL replace this choice only through the existing explicit preference-replacement option; additive server-only import SHALL preserve the current choice. No unsupported-window-icon notice SHALL be emitted.

#### Scenario: Original properties defaults
- **WHEN** an original properties source omits the window-icon preference
- **THEN** the candidate enables mirroring without an unsupported notice and the preview discloses that choice before confirmation
