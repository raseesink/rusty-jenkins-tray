## Why

The original Jenkins Tray grid can sort projects by build history dates. The Rust monitor needs that workflow so a user can find recently built jobs, successes and failures across a large watch list.

## What Changes

Add a session-only Sort jobs selector for the default order, latest build, latest success and latest failure. Keep server grouping and search in both monitor layouts.

## Capabilities

### New Capabilities

- `monitor-build-history-order`: Order shown projects within their controller by observed build history.

### Modified Capabilities

## Impact

Desktop presentation changes. Polling and job actions continue to use their current identities and observations.
