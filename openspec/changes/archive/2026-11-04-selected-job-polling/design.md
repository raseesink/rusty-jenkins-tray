## Context

The original ProjectsUpdateService serializes refreshes and reschedules its timer after completion. Current Rust modules provide validated saved selection, a native vault/client bridge, bounded blocking reads and status aggregation, but have no scheduler or monitoring state.

## Goals / Non-Goals

**Goals:** A working background worker and deterministic refresh-state boundary, integrated with the existing transport and credentials.

**Non-Goals:** Notifications, acknowledgement policy, UI rendering, native tray ownership, parallel HTTP batches and immediate preemption of blocking OS/HTTP calls.

## Decisions

- Keep Poller state keyed by controller plus relative job URL. Each refresh reconciles the saved selection and stages new results. On cancellation discard the staged batch; on ordinary per-job failure retain last-success details with an explicit error. Stale status is max(previous result, indeterminate), with activity cleared.
- Use a SnapshotSource trait to test state transitions without network timing. JenkinsSource caches a vault-created client or setup error per controller for one batch, then clears its cache; use real loopback HTTP tests to prove integration and token rotation.
- Inject a monotonic time function into refresh-state tests. Reports expose started/completed times and per-job last success. A shared delay function computes completion + 15 seconds minus current time using saturating duration arithmetic; the actual worker uses the same function with Instant elapsed time.
- Use one std thread, command channel and report channel. An initial batch runs immediately; the command channel interrupts idle waits. Drain pending commands before each batch to coalesce selections. Request IDs let UI consumers ignore obsolete reports without inspecting timestamps.
- Cancellation and stop flags are atomic. Cancel only affects the active batch; reset it before the next batch. A nonblocking stop request wakes the command wait, and shutdown/drop joins. Closing the report consumer stops the worker. Return closed/panicked worker errors without carrying panic payloads.
- Run deterministic state/source tests, gated real-thread concurrency/lifecycle tests and a real 15-second periodic integration test. Do not exempt the native worker adapter from coverage.

## Risks / Trade-offs

- [Blocking operations cannot be forcibly interrupted] → Check flags before/after each job. Shutdown waits for the current operation; HTTP obeys its configured timeout, while secure-store operations follow OS authorization behavior. The UI can request stop without blocking, then join once finished.
- [Sequential polling can be slow for many jobs] → Keep requests bounded and prevent overlap; optimize concurrency only after measuring the integrated application.
- [An old batch can finish after selection changes] → Tag reports with request IDs; the desktop must accept only the currently requested selection ID.
