## Why

The user cannot paste a URL copied from another app into Server URL on macOS. This build disables eframe defaults without enabling its native clipboard feature, leaving an internal application-only fallback.

## What Changes

- Enable eframe's native clipboard integration for macOS and Windows.
- Guard the normal application dependency graph against losing its native clipboard backend.
- Verify focused server fields accept paste events without submitting a draft automatically.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-controller-settings`: Explicit system clipboard paste support in server fields.

## Impact

Cargo feature selection and lockfile, dependency-graph and widget regressions, desktop documentation. Uses eframe's existing clipboard adapter and standard platform paste shortcuts. No bespoke clipboard reader or polling. The separately reported settings-loss-on-restart issue is the following cycle.
