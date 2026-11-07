## Why

The monitor's Dark theme checkbox is session-only, so restarting unexpectedly returns the application to light mode. A durable preference completes this existing everyday presentation control without changing monitoring behavior.

## What Changes

- Save the existing explicit light/dark choice in non-secret settings and restore it on desktop creation.
- Preserve light mode defaults for older files without rewriting them on open; reject malformed preference values.
- Persist before publishing checkbox changes, retain the committed choice after save failure, and show a retryable error.
- Keep fixture-only sessions usable without a settings store and preserve local theme through legacy imports.

## Capabilities

### New Capabilities

- `desktop-theme-preference`: durable explicit light/dark presentation with failure rollback and monitoring isolation.

### Modified Capabilities

None. Existing monitor theme controls and palettes remain intact.

## Impact

Configuration encoding/defaults, desktop startup/theme checkbox and preference-only settings reconciliation, settings mutation admission, configuration/widget/lifecycle regressions and documentation. No renderer changes, automatic system-theme mode, legacy theme guessing, network access or external publication.
