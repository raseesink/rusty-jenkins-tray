## Why

Background polling supplies snapshots but cannot yet distinguish build regressions, recoveries or repeated failures, or silence an acknowledged problem. These decisions are needed before wiring desktop notifications and tray state.

## What Changes

- Track build starts/completions across fresh reports without startup, duplicate or stale-read notifications.
- Classify completed builds as successful, regressed, fixed, improved, still failing, still unstable or aborted; expose typed events carrying controller/job identity and labels.
- Add master/per-kind notification filtering while advancing history even when muted.
- Add session-scoped project and per-build acknowledgement, effective tray aggregation and explicit clearing. New builds expire build acknowledgement; stale errors remain visible.

## Capabilities

### New Capabilities
- `build-notification-policy`: Build activity events, filtering and acknowledgement-aware tray state.

### Modified Capabilities
None. The raw polling report and tray renderer retain their existing contracts.

## Impact

New portable policy module and integration tests using actual polling reports. No new dependencies. Native notification/sound delivery, persistent preferences/acknowledgements and desktop ownership remain in subsequent desktop work.
