## Why

The interactive tray preview has Windows runtime evidence. macOS needs its own
native launch, animation and lifecycle evidence against the actual development
bundle.

## What Changes

- Exercise background tray preview startup from a disposable macOS development app
  in the native test gate.
- Keep the macOS window hidden after the first native paint on background launches.
- Document the native menu-bar checks and record the observed macOS behavior and
  strict production coverage.

## Capabilities

### New Capabilities

### Modified Capabilities

- `desktop-tray-shell` gains a repeatable macOS development-bundle preview check
  alongside the existing native smoke verification.

## Impact

The macOS desktop tests, runtime verification instructions and evidence record
are affected.
