## MODIFIED Requirements

### Requirement: Operate native tray while hidden
The application SHALL create its tray icon on the desktop event thread, reuse the existing health renderer/tooltip and advance building animation every 125 milliseconds. Closing the window SHALL hide it while monitoring continues. The tray SHALL offer open, Settings, About, hide, refresh and quit; open SHALL show/focus the window. Settings and About SHALL reveal/focus the existing session at the requested page without creating services or requesting refresh. Settings SHALL be disabled when no settings store is available; stale unavailable Settings events SHALL only reveal the current page. A tray failure SHALL be visible and SHALL NOT strand a hidden window.

#### Scenario: Close to tray and reopen
- **WHEN** the window is closed and later opened from its tray menu
- **THEN** the process keeps monitoring between those actions and the same window becomes visible again

#### Scenario: Open a page from the tray
- **WHEN** the user chooses Settings or About while the window is hidden
- **THEN** the same window is shown and focused on the requested page, with monitoring state and accepted work retained

## ADDED Requirements

### Requirement: Guard page navigation during accepted work
Tray and button page navigation SHALL share admission and cleanup behavior. Ordinary page navigation SHALL dismiss unsent job/removal/login confirmations, cancel uncommitted import inspection/preview and clear sensitive credential/build-option drafts while retaining non-secret server drafts and accepted background work. About SHALL retain its originating page for Back navigation; Settings SHALL leave About and select Settings. If an import commit is active or has an unresolved outcome, either destination SHALL reveal Settings with the import state intact. Shutdown SHALL ignore page navigation. Same-frame page navigation SHALL discard newly collected monitor job actions and refresh shortcuts.

#### Scenario: Accepted import takes precedence
- **WHEN** About or Settings is requested during an accepted or uncertain import commit
- **THEN** Settings and its import state remain visible without cancelling or restarting the commit

#### Scenario: Navigate with a pending build
- **WHEN** a build action is already accepted and the user navigates to Settings or About
- **THEN** the accepted action retains its captured identity and completes normally while unsent dialogs/drafts are dismissed

#### Scenario: Quit already accepted
- **WHEN** a tray page event arrives after Quit
- **THEN** it neither reopens the window nor changes the shutdown sequence

#### Scenario: Explicit terminal action shares a frame with navigation
- **WHEN** Quit or Hide is activated in the same frame as Settings or About
- **THEN** the terminal request is honored while newly collected monitor actions are discarded
