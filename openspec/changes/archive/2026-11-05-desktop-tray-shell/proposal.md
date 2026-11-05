## Why

The Rust library has monitoring, rendering and acknowledgement policy but no executable window or native tray icon. A working desktop shell is now needed to prove those pieces operate together on the intended platforms.

## What Changes

- Add a runnable eframe/egui desktop application with native tray ownership on macOS and Windows.
- Connect saved configuration, the native credential vault, background worker and notification policy; accept only current worker revisions.
- Show a modern server-grouped searchable job view, readable status/error/build details, refresh/cancel and theme controls.
- Support close-to-tray, tray open/hide/refresh/quit actions, status tooltip and 125ms building animation while hidden.
- Add headless UI/lifecycle tests and a real native smoke mode to exercise window/tray creation, updates, hide/show and shutdown with fixture data; include native adapter coverage.

## Capabilities

### New Capabilities
- `desktop-tray-shell`: Runnable window, monitoring integration and native tray lifecycle.

### Modified Capabilities
None. Existing polling, notification and rendering contracts are reused.

## Impact

Add eframe/egui, tray-icon and headless UI-test dependencies, an executable, desktop modules, native smoke/coverage commands and CI updates. Server/project editing, native notification/sound delivery, browser/build actions and packaging remain subsequent roadmap work; existing saved configuration can be opened through the executable.
