## Why

Jenkins Tray lets users hear different sounds for failing, still failing, fixed and successful builds. Rusty Jenkins Tray can preview a WAV but cannot yet associate it with a build outcome.

## What Changes

- Save or clear a WAV for each of the four original outcomes.
- Play a matching WAV from the accepted build activity even if banners are disabled.
- Preview compatibility and retain supported sound paths when replacing preferences from a legacy file.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `native-desktop-alerts` adds saved custom sounds and batch playback.
- `legacy-configuration-import` retains supported local sound paths.

## Impact

Version-two preferences gain an optional sound map. Settings and the alert worker reuse the existing WAV playback path.
