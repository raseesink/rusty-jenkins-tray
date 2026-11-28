## Why

The update workflow can save an authenticated archive, but About cannot report whether it has the expected package structure. The existing offline inspector can connect that evidence to the saved download.

## What Changes

- Offer explicit package inspection for the archive saved in this session.
- Verify the file against the authenticated metadata captured for that download and report the resulting package summary.
- Run the inspection off the event thread with cancellation and owned shutdown.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-update-download` adds an explicit offline inspection action and its lifecycle.

## Impact

The existing download worker lifecycle gains a second operation. Native publisher trust and installation remain separate stages.
