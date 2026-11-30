## Why

The automated smoke checks that all tray frames install, then exits. Reviewing the animation in the macOS menu bar or Windows notification area needs a predictable live fixture that stays available at normal speed.

## What Changes

- Add an explicit tray preview launch mode with a fixture running build and the normal native icon and animation.
- Support starting hidden, revealing the window from the tray and quitting through the native menu.
- Document the preview command and how to check the running ring and sweep.

## Capabilities

### Modified Capabilities

- `desktop-tray-shell` gains a native tray preview for visual acceptance.

## Impact

Desktop startup options, fixture service isolation, native lifecycle tests and desktop documentation.
