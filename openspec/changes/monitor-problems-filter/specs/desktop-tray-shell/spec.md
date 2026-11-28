## ADDED Requirements

### Requirement: Filter the monitor to reported problems

Both monitor layouts SHALL offer a keyboard-operable Problems only control, off on startup and retained for the desktop session. It SHALL combine with the existing job search. A problem is a failed, unstable or indeterminate row, including stale read errors, or a visible stuck queue observation. The filter SHALL use the monitor's raw result and current queue visibility rules. Active filtering SHALL reveal matching rows within their controller groups and preserve prior disclosure choices for return to the unfiltered view. Filtering SHALL only affect presentation.

#### Scenario: Find problems among many jobs

- **WHEN** the user enables Problems only with a report containing healthy and problematic jobs
- **THEN** both layouts display the matching problematic rows grouped by controller, including acknowledged failures

#### Scenario: Combine problem filtering and search

- **WHEN** a user searches with Problems only enabled
- **THEN** matching jobs satisfy both controls, and clearing both restores prior controller disclosure

#### Scenario: Distinguish an empty filter from startup

- **WHEN** there are no matching problems
- **THEN** the monitor explains the empty filter when observations exist and keeps the existing waiting or unconfigured explanation when there are no observations
