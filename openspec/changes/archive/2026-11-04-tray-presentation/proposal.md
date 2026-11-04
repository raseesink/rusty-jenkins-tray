## Why

The status core needs a visible representation before native tray integration. A shared icon renderer and tooltip contract keep macOS and Windows health/activity displays consistent.

## What Changes

- Render transparent 32×32 RGBA tray icons with health color and a distinct success, warning, failure, or unknown glyph.
- Provide readable tooltips for all result and activity states.
- Render eight deterministic building frames, advancing every 125 ms and retaining health color; stuck state stays visible.

## Capabilities

### New Capabilities
- `tray-presentation`: Portable tray icon pixels, activity animation, and status tooltip.

### Modified Capabilities

None. Existing build-status inputs are reused unchanged.

## Impact

Adds a pure Rust presentation module and integration tests. Native tray installation, timers, and window interactions remain in the desktop-shell cycle.
