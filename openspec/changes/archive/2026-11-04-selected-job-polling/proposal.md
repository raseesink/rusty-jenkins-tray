## Why

Configuration, native credentials, Jenkins reads and tray rendering exist independently. Connect them through a background polling worker so selected jobs produce current snapshots and tray health without blocking a future desktop event loop.

## What Changes

- Refresh only saved selections across controllers, reloading credentials each batch and retaining last-known snapshots on errors.
- Report stale/error/cancelled jobs explicitly; stale data must not appear healthy or keep an old activity animation running.
- Add a worker with immediate initial refresh, manual refresh, coalesced pending requests, no overlapping batches and automatic refresh 15 seconds after completion.
- Tag reports with request IDs so UI consumers can reject results from obsolete selections.
- Support cooperative cancellation and joined shutdown without publishing in-flight results after cancellation/shutdown.

## Capabilities

### New Capabilities
- `selected-job-polling`: Selected-job refresh, stale state, scheduling and worker lifecycle.

### Modified Capabilities

None. Reuses existing configuration, vault, read client and status aggregation.

## Impact

Adds monitoring state, a real Jenkins snapshot source and a std-thread/channel worker. No new dependencies. Notifications, acknowledgements, desktop UI and native tray ownership remain subsequent cycles.
