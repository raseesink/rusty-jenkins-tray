## ADDED Requirements

### Requirement: Start optionally hidden behind a working tray
The executable SHALL accept --background to create its normal monitoring session with its window initially hidden and native tray operational. Interactive startup SHALL remain visible by default. Tray Open SHALL show/focus the same session. Native tray creation failure SHALL fail startup without leaving a hidden process, and later tray failure SHALL reveal the window. Background mode SHALL preserve supplied configuration and bundle requirements. Native smoke SHALL support isolated background startup, prove initial hidden state, open for capture, exercise tray animation/hide/reopen and clean shutdown, and fail if required evidence is missing.

#### Scenario: Background monitoring opens on demand
- **WHEN** a successfully started background session receives tray Open
- **THEN** the existing window becomes visible without creating another monitor or losing its settings identity

#### Scenario: Background native smoke
- **WHEN** fixture smoke runs with --background
- **THEN** it verifies initial hidden state and later visible captures and shutdown without accessing user configuration, credentials or instance locks

#### Scenario: Required bundle identity is unavailable
- **WHEN** a background launch requires a bundle identity that the executable does not have
- **THEN** startup SHALL reject it before acquiring settings ownership or returning a successful duplicate exit
