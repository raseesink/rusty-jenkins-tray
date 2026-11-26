# Compact monitor view

## Purpose

Allow faster scanning of monitored Jenkins projects while keeping the same project actions available on demand.

## Requirements

### Requirement: Scan projects in a compact monitor layout

The monitor SHALL offer a keyboard-operable Compact view toggle near search. The detailed layout SHALL open by default. Compact view SHALL keep the existing server grouping, search, stable job identity, friendly name preference and text status. Compact rows SHALL show the available last build number, running estimate and stale state. View changes SHALL use the current monitor data without requesting a refresh or changing settings or tray status.

#### Scenario: Scan monitored jobs
- **WHEN** the user enables Compact view
- **THEN** each matching project uses a short summary with its title, status and available build observations

#### Scenario: Open a compact project's actions
- **WHEN** the user activates a compact project title by mouse or keyboard
- **THEN** the same project actions and build details become reachable and any other open compact project closes

#### Scenario: Close project controls while a command runs
- **WHEN** the user closes the controls of a project with a pending or completed build command
- **THEN** the row retains that project's command status and the accepted operation is unaffected
