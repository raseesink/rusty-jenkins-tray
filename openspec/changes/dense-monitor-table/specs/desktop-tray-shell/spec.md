## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: Count monitor matches

All layouts SHALL show how many jobs match the current search and Problems only filters using current observations. The count SHALL include matches in collapsed groups and SHALL remain independent of scroll position and sort order.

#### Scenario: Count filtered jobs across controllers
- **WHEN** a user sets a search and enables Problems only
- **THEN** the monitor displays the number of jobs meeting both filters even if some matching rows are offscreen
