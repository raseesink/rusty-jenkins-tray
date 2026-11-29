## Why

Native Windows acceptance of `28a04f8` passed the tests and stopped at 99.98% line and 99.97% region coverage. Sound playback rejection and the final regular-file check on a saved archive need Windows evidence.

## What Changes

Exercise invalid Windows sound paths and system directories without changing the desktop environment. Verify archive validation against an opened non-file handle. Retain the existing acceptance thresholds and error contracts.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. The existing sound preview and saved archive requirements cover these outcomes.

## Impact

Windows fixtures, the internal boundaries they exercise, and review evidence. No package format, configuration, or dependency changes.
