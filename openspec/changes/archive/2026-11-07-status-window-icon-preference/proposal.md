## Why

The original app can mirror tray status in its main-window icon. Rust currently discards this preference during migration, so Windows users lose that status cue despite the shared renderer already supporting it.

## What Changes

- Persist a default-off status-window-icon preference, with immediate-save Presentation control and failure rollback.
- Emit native window-icon updates from effective tray health and activity, independently of tray installation; restore the platform default when disabled and avoid unchanged-frame churn.
- Preserve original JSON/properties icon preferences through explicit migration instead of reporting them unsupported.
- Document OS presentation limits: the native window icon applies where supported; this does not implement macOS Dock icon mutation.

## Capabilities

### New Capabilities

- `status-window-icon`: durable optional status mirroring in the native window icon.

### Modified Capabilities

- `legacy-configuration-import`: preserve the now-supported window-icon preference and remove its unsupported notice.

## Impact

Configuration serialization, shared desktop lifecycle, Presentation settings, import candidate/preview and tests/docs. Reuse existing RGBA rendering and egui viewport commands, without new dependencies or changes to Jenkins requests, notification policy, startup registration, release trust or Dock identity.
