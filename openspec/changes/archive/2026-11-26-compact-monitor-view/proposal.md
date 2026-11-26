## Why

The original monitor's grouped table lets users scan many projects at a glance. The Rust monitor's roomy cards put just two projects in view at a common window size because every card shows its complete set of actions.

## What Changes

- Add a session-only Compact view toggle beside monitor search.
- Show a short project row with build health and current observations. Let each row reveal the existing project actions and build details with the mouse or keyboard.

## Capabilities

### New Capabilities

- `compact-monitor-view`: A dense, accessible alternative layout for the same monitored jobs.

### Modified Capabilities

## Impact

Affects the monitor layout and desktop tests. Both views use the same report, search, status, tray, and project actions.
