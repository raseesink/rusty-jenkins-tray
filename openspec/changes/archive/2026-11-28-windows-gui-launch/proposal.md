## Why

The original Windows desktop app starts without opening a console. The Rust desktop executable currently links as a console application, so Windows can open an extra console alongside the tray app.

## What Changes

- Link the Windows desktop executable as a GUI application.
- Preserve fixed launch diagnostics on available stderr. Present the same error in a native dialog when stderr is unavailable.
- Add Windows PE and dialog acceptance checks.

## Capabilities

### Modified Capabilities

- `desktop-tray-shell` gains the Windows GUI-launch and startup-error presentation requirements.

## Impact

The desktop entry point, a Windows-only native dialog dependency, Windows acceptance tests and startup documentation.
