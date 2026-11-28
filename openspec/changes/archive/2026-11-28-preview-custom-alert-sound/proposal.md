## Why

The original supports local WAV files for build notifications. The Rust app currently offers only the operating system's notification sound. A preview lets users check a file and establishes playback for upcoming per-event sound preferences.

## What Changes

- Add an explicit WAV preview in Settings.
- Play on the existing background alert worker with a deadline and readable errors.
- Keep the preview entry in memory and use the app's existing notification permissions only for desktop notifications.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `native-desktop-alerts` adds local WAV preview.

## Impact

Settings, alert worker command handling, and the platform playback adapters change. The feature uses the existing process dependency.
