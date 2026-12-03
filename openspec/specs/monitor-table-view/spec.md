# Monitor table view

## Purpose

Let users scan and compare large groups of monitored Jenkins jobs alongside their build histories, with the same actions available from the card layouts.

## Requirements

### Requirement: Scan jobs in a dense table

The monitor SHALL offer a Table layout with Job, Status, Last build, Last success and Last failure columns. The header SHALL stay visible during vertical scrolling. The table SHALL show observed dates in UTC and a visible placeholder for absent or unrepresentable dates. It SHALL show readable text for building, stuck and stale states. Headers, states and actions SHALL be legible in light and dark themes at the supported minimum window size.

#### Scenario: Scan a table with partial build data
- **WHEN** a user opens the Table with jobs in different states and scrolls the rows
- **THEN** the column headers remain visible, observed dates appear in the corresponding columns, missing dates have a placeholder and job states are readable without color

### Requirement: Compare jobs within or across controllers

The Table SHALL initially group rows by Jenkins controller. A keyboard-operable scope control SHALL allow the user to compare All controllers in a single list. The flat list SHALL identify each row's controller and distinguish controllers with shared display names.

#### Scenario: Compare jobs with the same name
- **WHEN** the user switches to All controllers and multiple controllers contain jobs with the same name
- **THEN** the jobs appear in one list with distinct controller identities

### Requirement: Sort table columns by mouse and keyboard

Each Table header SHALL be operable by mouse and keyboard and indicate the active sort direction visibly and to accessibility clients. Re-activating the selected header SHALL reverse its direction. A grouped sort SHALL order jobs within each controller, and an all-controller sort SHALL order the full list. Rows with equal keys SHALL retain canonical monitor order in either direction. Missing or unrepresentable dates SHALL follow dated rows in either direction. Changes to sorting and controller scope SHALL use current observations without triggering a poll or altering tray state.

#### Scenario: Reverse the last success sort
- **WHEN** a user activates Last success and activates it again using the keyboard
- **THEN** date order and its announced direction reverse, equal dates retain their order and jobs without a usable date remain last

### Requirement: Keep focus and actions attached to a job

The Table SHALL provide access to existing job actions and build details by mouse and keyboard. A refresh or row movement SHALL preserve the focused matching job and the target of an open job action or detail view. A job that leaves the available results SHALL never cause its actions to target the row now at its former position.

#### Scenario: Refresh a focused job while sorted
- **WHEN** a poll changes the position of a focused job that remains in the Table
- **THEN** focus remains on that job and activating its details or action targets that same job
