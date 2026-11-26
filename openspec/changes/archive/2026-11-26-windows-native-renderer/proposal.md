## Why

Hosted Windows run 42392834786 at 959010f confirms that the production Glow renderer cannot initialize because OpenGL 2.0+ is unavailable. Windows support must not depend on an optional modern OpenGL driver when a supported native graphics backend is available.

## What Changes

- Select eframe's Wgpu renderer for Windows normal, background and smoke launches; retain the current macOS Glow renderer.
- Keep the isolated diagnostic probe aligned with the shipping platform renderer.
- Preserve native tray integration, both screenshot captures, all animation frames, hide/reopen, clean shutdown and strict coverage gates.
- Validate the Windows production path with actual native/package execution before claiming compatibility or archiving this change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-tray-shell`: Windows desktop rendering must not require OpenGL 2.0+; unsupported native rendering must still fail explicitly without leaving a hidden monitoring process.

## Impact

Cargo target features and lockfile; native startup options and launch-boundary tests; isolated renderer probe; desktop documentation and platform evidence. No settings migration, graphics-driver installation, renderer-specific smoke shortcuts, source coverage exclusions or changes to publisher trust. The existing GitHub submission restriction remains in effect; local implementation is independent of permission to export source.
