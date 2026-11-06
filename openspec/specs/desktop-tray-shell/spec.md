# Desktop tray shell

## Purpose

Run Jenkins monitoring as a desktop application with a readable job window and an independently operating native status tray.

## Requirements

### Requirement: Start monitoring from saved configuration
The executable SHALL load a supplied configuration file or the standard OS settings file (initially empty if missing), use the native credential vault and background polling, and accept only updates matching the latest requested worker revision. Startup/configuration and worker failures SHALL be explicit and redacted. Refresh and cancel SHALL remain available without blocking the event thread.

#### Scenario: Obsolete refresh finishes
- **WHEN** a manual refresh supersedes an in-flight request
- **THEN** the old report does not replace current window/tray state

### Requirement: Present monitored jobs
The window SHALL group jobs by server, provide case-insensitive search and light/dark theme controls, and display hierarchical job names, readable status, last build number and stale/error state. Empty and no-search-match states SHALL be explicit. Acknowledgement controls SHALL update effective tray health while preserving raw row status. The monitor SHALL use a compact header without a tagline, muted warm light surfaces and coordinated dark surfaces with distinct job cards. Primary Refresh SHALL be visually emphasized; all actions SHALL retain text labels and keyboard activation. Status SHALL remain readable as text as well as color in both themes. The desktop SHALL use an embedded regular-weight proportional UI font for body text of at least 16 points, secondary text of at least 14 points, and a distinct semibold face for buttons, headings and job titles. Font selection SHALL not depend on installed OS fonts or runtime network access. Existing symbol/Unicode fallback and keyboard operation SHALL be retained. Settings/About content SHALL remain reachable at the supported 640 by 420 point minimum window size in both themes. The bundled font copyright/license notice SHALL be viewable in About.

#### Scenario: Search nested job
- **WHEN** the user searches for any hierarchical name component with different case
- **THEN** matching jobs remain visible beneath their server and other jobs are hidden

#### Scenario: Switch presentation theme
- **WHEN** the user switches between light and dark theme
- **THEN** page, card, field and action surfaces use the selected palette and job status and existing actions remain readable and operable

#### Scenario: Compact monitor controls
- **WHEN** the monitor opens
- **THEN** its title, status and labelled controls appear above search without a tagline, with Refresh visually distinct from secondary actions

#### Scenario: Readable desktop on either platform
- **WHEN** the app renders with no optional OS fonts installed
- **THEN** monitor, Settings and About use the bundled typography, readable sizes and reachable controls in light and dark themes

### Requirement: Operate native tray while hidden
The application SHALL create its tray icon on the desktop event thread, reuse the existing health renderer/tooltip and advance building animation every 125 milliseconds. Closing the window SHALL hide it while monitoring continues. The tray SHALL offer open, hide, refresh and quit; open SHALL show/focus the window. A tray failure SHALL be visible and SHALL NOT strand a hidden window.

#### Scenario: Close to tray and reopen
- **WHEN** the window is closed and later opened from its tray menu
- **THEN** the process keeps monitoring between those actions and the same window becomes visible again

### Requirement: Shut down and verify native integration
Quit SHALL request cooperative worker stop, keep the event thread responsive while a current read finishes, then close the window and release native tray resources. The project SHALL provide automated UI/lifecycle tests and a native smoke mode that creates a real window/tray, updates status, hides/reopens and exits without accessing user credentials or settings. Smoke mode SHALL accept an explicit output directory and an optional expected macOS bundle-identity requirement, fail when that requirement is unmet, and create its capture directory before launch. Ordinary startup SHALL remain available without requiring a bundle. Production-source coverage SHALL include the executable and native adapter.

#### Scenario: Quit during a read
- **WHEN** quit is requested while a job read is active
- **THEN** no new work starts and the event loop remains responsive until the worker can be joined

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
