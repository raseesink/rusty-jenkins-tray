## Why

Build transitions are currently visible only inside the monitor. Users need native alerts while the window is hidden, with deliberate permission handling and independent saved delivery/sound choices.

## What Changes

- Add opt-in desktop alerts and optional system notification sounds, independent of activity-log recording controls but respecting existing event filters and acknowledgements.
- Add explicit check/allow/test controls with redacted authorization and delivery feedback. Never prompt for permission during startup, polling or automated smoke.
- Deliver accepted events on a bounded background worker using macOS UserNotifications and Windows WinRT toasts under the application's own identity.
- Invalidate queued alerts after preference/selection changes and discard pending delivery on Quit; do not replay suppressed/failed events.

## Capabilities

### New Capabilities

- `native-desktop-alerts`: Saved native delivery preferences, explicit permissions, bounded delivery worker and desktop integration on macOS/Windows.

### Modified Capabilities

None. Existing activity-only preference semantics remain intact; desktop delivery is a separate opt-in section.

## Impact

Configuration adds an optional defaulted delivery section to version-two files; older version-one/two files load with alerts/sound off. Desktop event processing, Settings, native startup and platform dependencies change. macOS requires the signed app bundle already supplied by this project. Windows registers an app-specific current-user notification identity on explicit permission setup. Click actions, custom sounds, installers and verified Windows runtime delivery remain separate parity work.
