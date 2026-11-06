## Why

The original checks for updates at startup, hourly and manually. Authenticated transport exists but the desktop never invokes it or presents its results. Add responsive orchestration without inventing a publisher identity.

## What Changes

- Add one background check at startup and hourly after each completion, with explicit manual checks sharing the same single slot.
- Present checking/current/new-version/error states and a clear unconfigured-build state; keep monitoring and shutdown responsive.
- Pin feed URLs and publisher public key through explicit build-time configuration, with no runtime environment or Jenkins credential fallback.
- Invalidate expired offers and suppress late results after shutdown. Do not automatically download, open links, extract or install.

## Capabilities

### New Capabilities

- `background-update-checks`: trusted configuration, background scheduling, result presentation and cooperative shutdown.

### Modified Capabilities

None.

## Impact

Release worker/service, desktop/About controls, executable wiring, TLS/widget/lifecycle tests and update documentation. No dependency or saved-configuration change. Public endpoint/key provisioning and OS-signed update installation remain separate release work.
