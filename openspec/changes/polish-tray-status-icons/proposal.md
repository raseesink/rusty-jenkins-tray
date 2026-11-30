## Why

The current tray animation jumps between eight positions, and its white dot can blend into a light taskbar. Running builds need a recognizable icon in the macOS menu bar and the Windows notification area, even when the shell displays a single frame.

## What Changes

- Redraw the health badge with smooth edges and readable result symbols.
- Show a soft sweep around a persistent running-build ring on both platforms.
- Keep the stuck marker and health symbol legible during activity.

## Capabilities

### Modified Capabilities

- `tray-presentation` — Refined health, building and stuck icon artwork.
- `desktop-tray-shell` — Shared animation cadence for the native icons.

## Impact

Shared Rust rasterizer, desktop frame scheduling and native smoke evidence. The optional window-icon mirror uses the same artwork and phase.
