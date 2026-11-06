## Why

The desktop wastes header space on a tagline and gives every button the same visual weight. Light mode lacks surface separation and feels too bright. Improve everyday scanning before adding more operational controls.

## What Changes

- Remove the tagline and compact the title/status header.
- Introduce warm muted light surfaces, coordinated dark surfaces, clearer cards and readable status accents.
- Give Refresh a primary treatment; retain readable text, keyboard activation and all existing actions.
- Verify layout and interaction in widget tests and inspect actual native light/dark screenshots.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-tray-shell`: compact visual hierarchy, themed surfaces and accessible action presentation.

## Impact

Desktop presentation and UI regressions only. No dependencies, configuration schema, tray-health policy or service behavior changes. Windows appearance uses the same UI code but still requires native Windows verification.
