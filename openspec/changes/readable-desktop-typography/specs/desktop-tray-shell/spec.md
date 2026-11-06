## MODIFIED Requirements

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
