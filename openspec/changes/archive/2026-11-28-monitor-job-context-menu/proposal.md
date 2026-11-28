## Why

The original monitor gives right-click access to job commands. The Rust monitor exposes them on cards, so compact-view users must first disclose the card to reach an action.

## What Changes

- Add a job-title context menu in both monitor layouts.
- Support secondary click and keyboard invocation.
- Share existing action controls and dispatch, including exact-target confirmations.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-tray-shell` adds job action menu access, ownership and dispatch behavior.

## Impact

The monitor renders a second surface for existing commands. The implementation shares their availability and target validation.
