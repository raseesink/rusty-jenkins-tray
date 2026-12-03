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
The window SHALL provide case-insensitive search and light/dark theme controls, and display hierarchical job names, readable status and stale/error state. Detailed and Compact SHALL show the last build number when available. The window SHALL group jobs by server in Detailed and Compact. Empty and no-search-match states SHALL be explicit. Acknowledgement controls SHALL update effective tray health while preserving raw row status. The monitor SHALL use a compact header without a tagline, muted warm light surfaces and coordinated dark surfaces with distinct job cards. Primary Refresh SHALL be visually emphasized; all actions SHALL retain text labels and keyboard activation. Status SHALL remain readable as text as well as color in both themes. The desktop SHALL use an embedded regular-weight proportional UI font for body text of at least 16 points, secondary text of at least 14 points, and a distinct semibold face for buttons, headings and job titles. Font selection SHALL not depend on installed OS fonts or runtime network access. Existing symbol/Unicode fallback and keyboard operation SHALL be retained. Settings/About content SHALL remain reachable at the supported 640 by 420 point minimum window size in both themes. The bundled font copyright/license notice SHALL be viewable in About.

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

### Requirement: Direct monitor keyboard access
The visible, focused monitor SHALL support plain F5 and the platform primary modifier plus R to request background refresh, and the platform primary modifier plus F to focus its search without changing the query. The primary modifier SHALL be Command on macOS and Control on Windows. Plain Escape while search has focus SHALL clear its query and release focus. Other modifiers, key releases and repeated key-down events SHALL NOT trigger shortcuts. Refresh SHALL be admitted at most once per frame, including simultaneous button activation. Shortcut hints SHALL be discoverable from the Refresh and search controls without replacing their labels. Search focus SHALL remain reachable at the supported minimum window size in both themes.

#### Scenario: Refresh without moving focus
- **WHEN** the user presses plain F5 or Command/Ctrl+R on the active monitor
- **THEN** one refresh uses the existing worker revision lifecycle and repeated key-down events do not request additional work

#### Scenario: Find and clear
- **WHEN** the user presses Command/Ctrl+F with an existing query
- **THEN** the search field receives focus with that query unchanged, and a later plain Escape clears it and releases focus

### Requirement: Keyboard admission respects current navigation
Monitor shortcuts SHALL NOT execute while hidden, unfocused, quitting, on Settings/About, or while build-options, abort-confirmation or queue-confirmation dialogs are open. Same-frame navigation to Settings/About, hide or quit SHALL discard collected monitor shortcuts. Escape outside focused monitor search SHALL preserve other controls' ordinary handling. Shortcut handling SHALL NOT submit builds, save settings or change acknowledgement, report history or activity by itself.

#### Scenario: Navigation wins
- **WHEN** a monitor shortcut arrives in the same frame as navigation, hide or quit
- **THEN** navigation takes effect without the shortcut requesting refresh or taking search focus

#### Scenario: Dialog owns keyboard
- **WHEN** a build-options or confirmation dialog is open and the user presses a monitor shortcut
- **THEN** the monitor does not refresh or take search focus and the dialog remains responsible for its keys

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

### Requirement: Show when the monitor last checked Jenkins
The monitor SHALL show the completion time in explicitly labeled UTC for the latest accepted, non-cancelled batch in this session that checked at least one selected job. Failed reads SHALL still count as check attempts and their existing stale/error states SHALL remain visible. The time SHALL come from the worker at batch completion. The label SHALL be readable near search in both themes at the supported minimum window size.

#### Scenario: Check completes with a read error
- **WHEN** the worker completes a current batch with one or more selected jobs and a read fails
- **THEN** the last-check label advances to the batch completion time and the affected job still shows its error

#### Scenario: Last check stays accurate during refresh
- **WHEN** a refresh is requested or the monitor receives an obsolete, cancelled or empty batch
- **THEN** the last-check label keeps the previous qualifying time, or remains absent before the first qualifying result

### Requirement: Render Windows without a modern OpenGL driver
Windows foreground, background and native smoke launches SHALL render through a native graphics backend that does not require an OpenGL 2.0+ driver. Normal and fixture launches SHALL use the same platform renderer policy. Existing native tray animation, light/dark captures, hide/reopen and clean shutdown verification SHALL remain required. Renderer initialization failure SHALL remain explicit and redacted in ordinary application output and SHALL NOT leave a hidden monitoring process. The isolated opt-in diagnostic probe SHALL exercise the same platform renderer policy without loading user settings or credentials.

#### Scenario: Windows has no modern OpenGL driver
- **WHEN** Windows provides a supported native graphics adapter but lacks an OpenGL 2.0+ driver
- **THEN** the foreground and background application can initialize, render and exercise its native tray/window lifecycle without installing an OpenGL driver

#### Scenario: Native graphics cannot initialize
- **WHEN** no usable native graphics adapter can initialize
- **THEN** startup fails with a redacted window error and owned monitoring resources are stopped without leaving a hidden process

#### Scenario: Diagnostic matches shipping renderer
- **WHEN** the isolated native initialization probe is explicitly requested on either supported platform
- **THEN** it uses that platform's shipping renderer policy while accessing no user settings, credentials or controllers

### Requirement: Disclose monitored jobs by controller

In the unfiltered monitor with grouping active, all layouts SHALL offer a keyboard-operable controller disclosure with visible controller identity and expanded state. Groups SHALL start expanded and remember their individual disclosure choices for the session by controller endpoint, including when display names match. A collapsed group SHALL hide its job rows while its monitoring, aggregate status, and accepted actions continue. The all-groups-collapsed view SHALL remain distinguishable from an empty monitor. Search SHALL reveal matching jobs and restore the unfiltered disclosure choices when cleared. Disclosure SHALL NOT write settings or request a refresh.

#### Scenario: Collapse one of two controllers
- **WHEN** the user collapses an expanded controller with the keyboard
- **THEN** only that controller's jobs are hidden and each grouped layout can reopen them

#### Scenario: Search inside a collapsed group
- **WHEN** a search matches jobs in a collapsed controller
- **THEN** the matching jobs are visible and clearing the search restores the collapsed state

#### Scenario: Collapse the last open group
- **WHEN** all monitored controller groups are collapsed
- **THEN** the controller headings remain visible without the empty-monitor message

### Requirement: Refresh native job tooltip independently

The tray tooltip SHALL reflect the current accepted report and acknowledgement-aware effective job statuses. Obsolete reports SHALL leave the tooltip unchanged. Cancelled batches and worker failure SHALL omit job details and retain the effective aggregate header. Changes in the job summary SHALL update the native tooltip even if the icon is identical. Animation frames SHALL NOT send unchanged tooltip text. Native tray update failure SHALL retain the existing visible-window recovery.

#### Scenario: Different failures with the same aggregate health
- **WHEN** an accepted refresh replaces a failed job with another failed job while aggregate health and animation are unchanged
- **THEN** the native tooltip changes to name the new affected job without reinstalling the icon

### Requirement: Open a monitored job action menu

The title of a job in either monitor layout SHALL open a contextual action menu on secondary click, Menu key or Shift+F10 with the title focused. Opening the menu SHALL keep compact disclosure intact. The menu SHALL be operable using the keyboard and dismiss on selection, Escape, or loss of the owning row. Only the current row SHALL own the menu, and it SHALL close on Hide, Settings, About or Quit.

Available actions SHALL match the card controls for project and console links, build options, run, abort, queue cancellation, acknowledgement and stop monitoring. A menu selection SHALL use the same safety checks and confirmations as the corresponding card action. Navigation away or a terminal action in the same frame SHALL discard collected job commands.

#### Scenario: Compact row menu
- **WHEN** a collapsed compact title receives a secondary click
- **THEN** the job menu appears and the compact row remains collapsed

#### Scenario: Keyboard command for a running build
- **WHEN** the user opens a focused job title's menu from the keyboard and selects Abort build
- **THEN** the application requests confirmation for the exact observed build of that job

#### Scenario: Menu target disappears
- **WHEN** an open menu's job leaves the visible report or is filtered away
- **THEN** the menu closes and dispatches no command

### Requirement: Distinguish each project's status with a readable badge

Both monitor layouts SHALL present a job's raw result and current activity qualifiers in a dedicated status badge with its existing details tooltip. Badge text SHALL remain accessible and readable in both themes, with minimum 4.5:1 contrast against the badge background. The compact layout SHALL wrap adjacent controls and observations as needed at the minimum window size. Acknowledgement SHALL continue to influence aggregate tray status independently of the raw result in the badge.

#### Scenario: Scan a running failure

- **WHEN** a matching job is running with a failed result
- **THEN** both monitor layouts present the failed result and building activity together in readable badge text

#### Scenario: Acknowledge a failure

- **WHEN** the user acknowledges a failed job
- **THEN** its job badge continues to show the raw failure while the tray reflects effective health

### Requirement: Launch the Windows tray app as a GUI application

The Windows desktop executable SHALL use the Windows GUI subsystem so launching it does not allocate an extra console. Launch failures SHALL return a failing process status. If stderr is provided, the executable SHALL write the existing fixed redacted diagnostic there. If stderr is unavailable, the Windows executable SHALL show that diagnostic in a native error dialog. macOS and other application binaries SHALL retain their entry point behavior.

#### Scenario: Launch the app from the Windows desktop

- **WHEN** Windows starts the desktop executable
- **THEN** the operating system treats it as a GUI application and the existing tray and window startup continues

#### Scenario: Launch with invalid settings and no stderr

- **WHEN** the Windows executable cannot read the selected configuration and stderr is unavailable
- **THEN** it displays a native error dialog with the fixed configuration error and exits unsuccessfully after dismissal

#### Scenario: Capture launcher errors

- **WHEN** the launcher exits with an error and the parent provides stderr
- **THEN** the parent can capture the same redacted diagnostic without dismissing a dialog

### Requirement: Filter the monitor to reported problems

All monitor layouts SHALL offer a keyboard-operable Problems only control, off on startup and retained for the desktop session. It SHALL combine with the existing job search. A problem is a failed, unstable or indeterminate row, including stale read errors, or a visible stuck queue observation. The filter SHALL use the monitor's raw result and current queue visibility rules. Active filtering in grouped views SHALL reveal matching rows within their controller groups and preserve prior disclosure choices for return to the unfiltered view. Filtering SHALL only affect presentation.

#### Scenario: Find problems among many jobs

- **WHEN** the user enables Problems only with a report containing healthy and problematic jobs
- **THEN** each layout displays the matching problematic rows in the selected scope, including acknowledged failures

#### Scenario: Combine problem filtering and search

- **WHEN** a user searches with Problems only enabled
- **THEN** matching jobs satisfy both controls, and clearing both restores prior controller disclosure

#### Scenario: Distinguish an empty filter from startup

- **WHEN** there are no matching problems
- **THEN** the monitor explains the empty filter when observations exist and keeps the existing waiting or unconfigured explanation when there are no observations

### Requirement: Show the monitored project's Jenkins address

The existing job details disclosure SHALL show the full validated Open project address in both layouts and provide a keyboard-operable clipboard action for it. The destination SHALL derive from saved controller and job identity and preserve context paths and encoded job segments. An invalid destination SHALL offer no address or copy action. Copy SHALL follow existing job action precedence for navigation, hide and quit.

#### Scenario: Inspect and copy an encoded project address

- **WHEN** the user expands details and activates the project address copy action
- **THEN** the clipboard receives exactly the displayed address including the controller context and encoded path

#### Scenario: Keep the address available during a stale read

- **WHEN** the job has a validated destination and its observation is stale or has no build metadata
- **THEN** both layouts still offer that project address when details are expanded

#### Scenario: Suppress an unavailable destination

- **WHEN** a job key cannot produce a validated navigation destination
- **THEN** its details expose no project address or copy action

### Requirement: Preview the native tray with an isolated running build
The executable SHALL accept `--preview-tray` to show a fixture running build through the native tray at the normal animation cadence. Preview SHALL run until explicit quit. It SHALL support `--background` and honor `--require-bundle`. It SHALL reject combinations with `--config`, `--smoke`, or `--smoke-output`. It SHALL avoid loading or writing user settings, credentials, instance ownership, login registration and smoke captures, and SHALL NOT contact Jenkins or an update feed.

#### Scenario: Preview in a hidden window
- **WHEN** preview starts with `--background`
- **THEN** its native tray animates with the fixture running-build status
- **AND** the tray can reveal or quit the preview session

#### Scenario: Preview is isolated
- **WHEN** a normal monitoring session is already running
- **THEN** a preview can start independently without changing or revealing the normal session

### Requirement: Verify the macOS development bundle tray preview

The project SHALL provide a native macOS test of background tray preview in
an identity-checked development bundle. The test SHALL verify the preview
outlives the fixture smoke deadline, keeps the native viewport offscreen, and
leaves its isolated working directory untouched. The project SHALL document
how to check the menu-bar animation, window reveal, and clean quit interactively.

#### Scenario: Run the bundled preview from a disposable directory
- **WHEN** an ad-hoc signed development bundle starts with `--preview-tray --background --require-bundle` on a native macOS desktop
- **THEN** the preview is still running beyond the fixture smoke deadline
- **AND** WindowServer reports its viewport offscreen before any reveal action
- **AND** it has created no files in the disposable working directory

### Requirement: Display grouped build status from the native tray

The native tray menu SHALL offer **Display build status** on macOS and Windows, including in isolated fixture preview. It SHALL open and focus the current session's window on a scrollable, read-only build status view with a keyboard-accessible Back button. Back SHALL restore the originating page, including monitor search and filters. Navigation SHALL follow the existing cleanup, accepted import, hide and shutdown rules.

The view SHALL show all observed monitored jobs grouped by effective tray health in descending severity, including successful jobs even when they form the only group. Rows SHALL identify the monitored path and use stable job identity order within a group. For each configured controller, the row SHALL show its display name and its exact canonical address, including any Jenkins context path. The address SHALL wrap at the minimum supported window size. Rows SHALL identify building, stuck and stale observations where applicable. If no observations exist, the view SHALL say so.

Failed and unstable rows SHALL show available Jenkins-reported culprits explicitly associated with the last failed build number. Culprit names SHALL follow the existing plain-text rendering bounds and deduplication policy. Displayed paths, controller names and culprit names SHALL replace control characters, Unicode line separators and directional controls with spaces. The view SHALL use the session's existing observations and SHALL NOT initiate requests, modify settings or job state, or touch live services from fixture preview.

#### Scenario: Open status from a hidden monitor

- **WHEN** the user selects **Display build status** from the tray with an active search or filter in the hidden monitor
- **THEN** the existing window opens on build status with every observed job and Back restores the previous monitor filter and search

#### Scenario: Mixed health and contributors

- **WHEN** observed jobs include an unstable or failed job with last-failure culprits and healthy or acknowledged jobs
- **THEN** affected jobs and healthy jobs appear under their effective result headings, with available contributors labeled by the last failed build number

#### Scenario: No observations or stale observations

- **WHEN** a session has no observations or an observation could not be refreshed
- **THEN** the view explains the empty state or identifies the stale row and suppresses obsolete activity, as applicable

#### Scenario: Distinguish identical job paths on controllers with the same name

- **WHEN** observed jobs on two configured controllers have the same path and both controllers have the same display name
- **THEN** each job row shows the address of the controller that reported it, including any Jenkins context path

### Requirement: Navigate Settings by category

Settings SHALL provide a clearly selected, keyboard-operable selector for Servers and projects, Notifications, and General in the same order. The selector SHALL remain visible while the active category scrolls at the minimum supported window size in both themes. Servers and projects SHALL contain controller editing, authentication, and project selection. Notifications SHALL contain build activity preferences, desktop alert controls, and custom sound settings. General SHALL contain presentation, refresh, automatic update and login launch settings.

Settings SHALL start on Servers and projects and remember its selected category within the desktop session for ordinary Settings entry. Category navigation SHALL retain nonsensitive drafts, discard unsent credential drafts and server removal confirmations when leaving Servers and projects, and discard unconfirmed login changes when leaving General. Switching categories SHALL neither save settings nor request a refresh, and SHALL retain accepted background work. The original-settings import entry SHALL be available from each category. An open import SHALL use a dedicated view with category controls suspended, retain existing navigation and commit precedence, and return to the originating category after cancellation or dismissal. Returning to the monitor SHALL discard concurrent actions from the departing Settings view.

#### Scenario: Find preferences with the keyboard

- **WHEN** a user activates Notifications or General with the keyboard
- **THEN** only that category's controls appear below the selector and the selected category is visibly and accessibly identified
- **AND** the selector remains reachable while scrolling the category

#### Scenario: Return to Settings in the same session

- **WHEN** the user returns to the monitor after selecting General and invokes the native Settings command
- **THEN** Settings opens on General without writing settings or requesting a refresh

#### Scenario: Leave an edit or confirmation

- **WHEN** the user switches categories with an unsent credential draft, server removal confirmation, or login change confirmation
- **THEN** the unsent sensitive draft or confirmation is dismissed, nonsensitive server drafts remain available, and accepted work continues

#### Scenario: Open import outside Servers and projects

- **WHEN** the user opens original-settings import from Notifications or General
- **THEN** the import view replaces the category selector and its contents while the existing import guards apply
- **AND** cancelling the import returns to the originating category

#### Scenario: An edit arrives as the user returns to the monitor

- **WHEN** a Settings save action and Back to monitor activate in the same frame
- **THEN** the app returns to the monitor and the edit is discarded

### Requirement: Count monitor matches

All layouts SHALL show how many jobs match the current search and Problems only filters using current observations. The count SHALL include matches in collapsed groups and SHALL remain independent of scroll position and sort order.

#### Scenario: Count filtered jobs across controllers
- **WHEN** a user sets a search and enables Problems only
- **THEN** the monitor displays the number of jobs meeting both filters even if some matching rows are offscreen
