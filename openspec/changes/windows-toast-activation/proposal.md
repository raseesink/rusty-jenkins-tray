## Why

Windows toast requests currently have no activation handler, so clicking an already-delivered alert cannot explicitly reveal its owning running session. The settings-scoped reopen work establishes the intended Open behavior; callback lifetimes and UI-thread delivery now need a bounded implementation.

## What Changes

- Route Windows in-session toast activation through a fixed, coalescing Open signal consumed by the existing desktop session.
- Bind signals to the owning alert service, close them on stop/drop and retire per-toast callbacks when registrations are evicted or delivery fails.
- Register Windows callbacks before showing the toast and retain at most 32 owned registrations, with native removal on retirement.
- Initialize a fresh Windows notification setting during explicit Allow when the registered app identity has no setting yet. Submit a fixed silent notification with its popup suppressed, remove its exact history entry and query Windows for the resulting permission.
- Preserve permission controls, delivery queue bounds, payload privacy and Quit priority; callbacks cannot start builds, change settings or open external URLs.
- Keep macOS callback integration, cross-session notification relaunch and positive native Windows click evidence explicit pending work. Preserve the current macOS 11 minimum while the compatibility question is unresolved.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `native-desktop-alerts`: Windows in-session notification activation reveals its owning desktop through bounded, shutdown-aware callbacks.

## Impact

Portable activation signal and alert-service/desktop integration; Windows event registration and lifetime operations; source/unit/lifecycle tests and docs. No macOS binding replacement, protocol/COM relaunch registration, source export, new permission prompt or change to OS version support. The change stays active until actual required Windows verification is available.
