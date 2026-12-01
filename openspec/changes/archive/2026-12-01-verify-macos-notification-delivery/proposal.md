## Why

The signed macOS smoke can query notification permission. A separate delivery probe is needed to distinguish successful scheduling from an actual Notification Center entry.

## What Changes

- Add an explicit native probe that uses a temporary signed application and a generated notification identity.
- Require the exact silent fixture request to appear among delivered notifications and remove the probe's requests.
- Verify staging and the no-prompt path independently, and document the interactive run and the evidence it produces.

## Capabilities

### New Capabilities

### Modified Capabilities

- `native-desktop-alerts` gains an explicit macOS delivery verification procedure.

## Impact

The macOS notification adapter and its test fixtures share the scheduling path. The probe uses Notification Center and its own temporary application identity. The desktop app and normal automated smoke keep their current authorization behavior.
