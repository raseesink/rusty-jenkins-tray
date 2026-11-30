## Why

Observed jobs can have the same path on Jenkins controllers that share a display name. Their build status rows currently give the user no way to tell which controller reported each result.

## What Changes

- Show the canonical controller address as secondary text on each build status row with a configured controller.
- Keep the configured display name alongside the address so a controller remains recognizable by name and endpoint.

## Capabilities

### New Capabilities

### Modified Capabilities

- `desktop-tray-shell` adds controller address identification to the tray's grouped build status view.

## Impact

The shared macOS and Windows build status page and its UI tests use the canonical addresses already held in the local configuration.
