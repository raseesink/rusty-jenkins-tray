# Compact monitor view

## Purpose

Allow faster scanning of monitored Jenkins projects while keeping the same project actions available on demand.

## Requirements

### Requirement: Scan projects in a compact monitor layout

The monitor SHALL offer a keyboard-operable Compact view toggle near search. The detailed layout SHALL open when no preference has been saved. Compact view SHALL keep the existing server grouping, search, stable job identity, friendly name preference and text status. Compact rows SHALL show the available last build number, running estimate and stale state. View changes SHALL use the current monitor data without requesting a refresh or changing tray status.

#### Scenario: Scan monitored jobs
- **WHEN** the user enables Compact view
- **THEN** each matching project uses a short summary with its title, status and available build observations

#### Scenario: Open a compact project's actions
- **WHEN** the user activates a compact project title by mouse or keyboard
- **THEN** the same project actions and build details become reachable and any other open compact project closes

#### Scenario: Close project controls while a command runs
- **WHEN** the user closes the controls of a project with a pending or completed build command
- **THEN** the row retains that project's command status and the accepted operation is unaffected

### Requirement: Remember the chosen layout for each settings file

The desktop SHALL restore the layout from its settings at startup. A change SHALL take effect only after the settings store accepts it, or immediately in a session without a store. Existing settings without the preference SHALL retain the detailed default. Importing legacy preferences SHALL preserve the current layout choice. A failed save SHALL keep the current layout and show retryable feedback.

#### Scenario: Restart with the same settings
- **WHEN** the user changes the layout and later launches the desktop with the same settings file
- **THEN** the saved layout is used on opening the monitor

#### Scenario: Saving the layout fails
- **WHEN** the layout change cannot be saved
- **THEN** the existing checkbox, rows and open compact project remain as they were and the user can retry

#### Scenario: Change layout during a build request
- **WHEN** the user successfully switches layouts while a build command is running
- **THEN** the same project retains the accepted command and feedback without an extra refresh
