## Why

The tray can report a problem across several controllers. The monitor can search by name and sort by build dates, but a user still has to scan healthy jobs to find affected rows.

## What Changes

- Add a keyboard-operable Problems only filter to both monitor layouts.
- Combine it with job search and retain unfiltered controller disclosure choices.
- Distinguish a filter with no matching jobs from startup and an empty configuration.

## Capabilities

### Modified Capabilities

- `desktop-tray-shell` gains a problems-only job view using existing observations.

## Impact

The desktop monitor controls and render filtering, fixture tests and monitor guide.
