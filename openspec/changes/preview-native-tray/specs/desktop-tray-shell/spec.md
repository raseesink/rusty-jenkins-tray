## ADDED Requirements

### Requirement: Preview the native tray with an isolated running build
The executable SHALL accept `--preview-tray` to show a fixture running build through the native tray at the normal animation cadence. Preview SHALL run until explicit quit. It SHALL support `--background` and honor `--require-bundle`. It SHALL reject combinations with `--config`, `--smoke`, or `--smoke-output`. It SHALL avoid loading or writing user settings, credentials, instance ownership, login registration and smoke captures, and SHALL NOT contact Jenkins or an update feed.

#### Scenario: Preview in a hidden window
- **WHEN** preview starts with `--background`
- **THEN** its native tray animates with the fixture running-build status
- **AND** the tray can reveal or quit the preview session

#### Scenario: Preview is isolated
- **WHEN** a normal monitoring session is already running
- **THEN** a preview can start independently without changing or revealing the normal session
