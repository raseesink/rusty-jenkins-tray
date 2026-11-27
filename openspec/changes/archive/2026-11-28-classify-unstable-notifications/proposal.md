## Why

The original Settings exposed a Treat unstable as failed preference. The Rust app already distinguishes unstable results and lets users mute individual event kinds, but it currently reports this legacy preference as unsupported.

## What Changes

Add an optional notification classification rule. When enabled, transitions between failed and unstable builds count as continued failure while their original Jenkins results remain visible. Preserve the source preference in both legacy import formats when the user chooses to replace preferences.

## Capabilities

### New Capabilities

### Modified Capabilities

- `notification-preferences`: Save and apply the unstable classification choice.
- `legacy-configuration-import`: Decode and preview the original choice in both formats.

## Impact

Change notification categorization for future observations when opted in. Existing Rust settings keep the current behavior until the user changes the preference.
