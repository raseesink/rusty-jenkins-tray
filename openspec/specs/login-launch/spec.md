# Login launch Specification

## Purpose

Let users explicitly configure this installed Jenkins tray monitor to launch at their next login with exact application and settings identity.

## Requirements

### Requirement: Capture a supported exact login target
Registration SHALL capture an absolute executable and resolved settings path, preserve spaces/Unicode without shell interpretation, and launch with --background and --config. macOS SHALL require the expected app-bundle identity and executable layout, include --require-bundle and use a user LaunchAgent with RunAtLoad, no KeepAlive or immediate bootstrap. Windows SHALL use one current-user Run value with quoted executable/settings paths and at most 260 UTF-16 code units. Unsupported, ambiguous, control-bearing, reserved settings or oversized targets SHALL fail explicitly without registration. No credentials or controller data SHALL be included.

#### Scenario: Installed app uses custom settings
- **WHEN** the user enables login launch from a supported installation using custom settings
- **THEN** the native registration captures that executable and absolute settings path and will request the existing background/duplicate-session lifecycle at login

#### Scenario: Target cannot be represented without changing its meaning
- **WHEN** a Windows target contains ordinary-namespace aliases such as trailing dots/spaces or reserved DOS device components, or a macOS target contains XML-forbidden FFFE/FFFF characters
- **THEN** registration SHALL reject it before writing an entry rather than reinterpreting a path or producing invalid XML

### Requirement: Inspect and mutate only deliberately
Startup and polling SHALL NOT create, repair or remove login registrations. Settings SHALL provide explicit background Check, Enable and Disable controls. Inspection SHALL distinguish unchecked, absent, this target, recognized different target and foreign content. Disable SHALL affect only the exact inspected current target. Replacing a recognized prior target SHALL require confirmation naming the previous and new application/settings paths; dismissal, hiding, Settings exit or Quit SHALL discard undispatched replacement. Foreign registrations SHALL remain untouched with an explicit conflict state. Registration state SHALL be OS storage state, not a persisted JSON boolean.

#### Scenario: Application was moved
- **WHEN** inspection finds a recognized registration for a different installation or settings file
- **THEN** the UI offers explicit replacement confirmation and never retargets it automatically

#### Scenario: Unrecognized content occupies the application entry
- **WHEN** inspection finds foreign content
- **THEN** automatic and explicit enable/disable/replacement cannot overwrite or delete it

### Requirement: Protect inspected state and native storage
Cooperating registration mutations SHALL serialize across settings sessions and compare the complete inspected value with current storage before changing it. Changed state or lock contention SHALL fail without mutation and require another inspection. macOS storage SHALL use a bounded UTF-8 regular file, reject symlinks/nonregular/oversized content and publish complete replacement atomically. Windows SHALL use only the application value and reject unsupported value types or oversized content. Successful changes SHALL be read back before reporting configured/absent state. Errors SHALL be redacted and failures SHALL never be reported as success.

#### Scenario: Another session changes the entry before confirmation
- **WHEN** the user confirms a captured replacement after storage changed
- **THEN** the operation reports conflict and preserves the new external value

### Requirement: Keep management responsive and honest
One registration command SHALL be outstanding at a time on a background worker. Accepted work SHALL retain its captured identity, finish through hide/navigation and responsive Quit, and never trigger a Jenkins refresh or write. Quit SHALL reject new commands and wait without blocking the event thread; worker panic SHALL yield a redacted error and unknown state. UI feedback SHALL distinguish configured-for-login from OS permission or proof of actual launch, and explain that changes apply to later login without restarting the current session. Smoke and previews SHALL use isolated fixture services and SHALL NOT register this development checkout.

#### Scenario: Quit during a delayed change
- **WHEN** a registration write is in flight and Quit begins
- **THEN** no new management command starts, the UI remains responsive and shutdown waits for the captured write
