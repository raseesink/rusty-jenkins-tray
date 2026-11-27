## ADDED Requirements

### Requirement: Disclose monitored jobs by controller

In the unfiltered monitor, both layouts SHALL offer a keyboard-operable controller disclosure with visible controller identity and expanded state. Groups SHALL start expanded and remember their individual disclosure choices for the session by controller endpoint, including when display names match. A collapsed group SHALL hide its job rows while its monitoring, aggregate status, and accepted actions continue. The all-groups-collapsed view SHALL remain distinguishable from an empty monitor. Search SHALL reveal matching jobs and restore the unfiltered disclosure choices when cleared. Disclosure SHALL NOT write settings or request a refresh.

#### Scenario: Collapse one of two controllers
- **WHEN** the user collapses an expanded controller with the keyboard
- **THEN** only that controller's jobs are hidden and either monitor layout can reopen them

#### Scenario: Search inside a collapsed group
- **WHEN** a search matches jobs in a collapsed controller
- **THEN** the matching jobs are visible and clearing the search restores the collapsed state

#### Scenario: Collapse the last open group
- **WHEN** all monitored controller groups are collapsed
- **THEN** the controller headings remain visible without the empty-monitor message
