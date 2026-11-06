## Why

Users cannot identify the running Rust build or share safe operational context from its window. The original has About and rolling logs; a bounded, deliberately redacted session report provides a useful first support surface before persistent logging and update delivery.

## What Changes

- Add an About page with package version, license and runtime platform, reachable from the monitor and Settings.
- Keep the latest 64 session events: startup, requested/cancelled refresh, accepted report totals, worker/tray failure and shutdown request.
- Provide an explicit copy action for a plain-text support report with aggregate configuration counts and this history.
- Construct diagnostics solely from fixed event types, booleans and counts; never ingest labels, addresses, paths, credentials or server responses.
- Document that history is memory-only and resets at exit. Startup persistence, update checks and support for other service diagnostics remain subsequent cycles.

## Capabilities

### New Capabilities

- `session-diagnostics`: About metadata and bounded privacy-preserving operational support snapshots.

### Modified Capabilities

None.

## Impact

Portable desktop state, a small diagnostics module, widget/unit tests and operational documentation. No dependency additions, filesystem logging or network requests. The native OS clipboard receives a report only after the explicit Copy action.
