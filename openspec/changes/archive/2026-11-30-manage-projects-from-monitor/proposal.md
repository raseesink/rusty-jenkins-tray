## Why

The monitor offers a direct project picker when a controller has no monitored jobs. Once the first job is selected, changing that controller's selection requires finding it again in Settings.

## What Changes

- Add a keyboard-operable Manage projects action beside each visible populated controller heading in both monitor layouts.
- Use the same Settings picker and guards as the existing Choose projects action.

## Capabilities

### New Capabilities

### Modified Capabilities

- `desktop-project-selection` extends monitor shortcuts to controller groups with monitored jobs.

## Impact

The change affects shared desktop monitor widgets and their tests on Windows and macOS. It uses the existing Settings selection and discovery flow.
