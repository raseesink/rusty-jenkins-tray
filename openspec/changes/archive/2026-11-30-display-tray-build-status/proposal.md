## Why

The tray tooltip can list only two jobs. A dedicated build status view makes the full monitoring summary and Jenkins-reported failure contributors available directly from the tray.

## What Changes

- Add **Display build status** to the native tray menu on macOS and Windows, including fixture preview.
- Open a read-only view of all observed jobs grouped by effective health, with current activity and available last-failure contributor names.
- Preserve the originating monitor, Settings or About view, including monitor search and filters.

## Capabilities

### New Capabilities

### Modified Capabilities

- `desktop-tray-shell` adds a tray command and a grouped build status view.

## Impact

The native tray menu, desktop navigation and build detail presentation use the existing accepted polling state. The view requires no new settings, dependencies or Jenkins requests.
