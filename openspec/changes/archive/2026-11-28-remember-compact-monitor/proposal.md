## Why

Users who monitor many jobs have to enable Compact view each time they launch the app. Remembering the layout restores the view they chose for that settings file.

## What Changes

- Save the Compact view toggle through the existing settings store and restore it when the desktop opens.
- Keep Detailed view as the default for older and new settings, and show a retryable error if saving fails.
- Apply successful layout changes without refreshing Jenkins or resetting current monitor state.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `compact-monitor-view` gains a durable layout preference.

## Impact

The monitor toggle and versioned settings document gain one presentation preference. The change uses the same persistence path on macOS and Windows.
