## MODIFIED Requirements

### Requirement: Operate native tray while hidden
The application SHALL create its tray icon on the desktop event thread, reuse the shared health renderer and tooltip, and advance the building sweep in both the macOS menu bar and Windows notification area. Closing the window SHALL hide it while monitoring continues. The tray SHALL offer open, Settings, About, hide, refresh and quit. Open SHALL show and focus the window. Settings and About SHALL reveal and focus the existing session at the requested page without creating services or requesting refresh. Settings SHALL be disabled when no settings store is available. Stale unavailable Settings events SHALL only reveal the current page. A tray failure SHALL be visible and SHALL NOT strand a hidden window.

#### Scenario: Close to tray and reopen
- **WHEN** the window is closed and later opened from its tray menu
- **THEN** the process keeps monitoring between those actions and the same window becomes visible again

#### Scenario: Open a page from the tray
- **WHEN** the user chooses Settings or About while the window is hidden
- **THEN** the same window is shown and focused on the requested page, with monitoring state and accepted work retained

#### Scenario: Building while hidden
- **WHEN** an accepted report indicates a running build while the main window is hidden
- **THEN** the native tray switches to the activity icon and continues requesting its animation frames
