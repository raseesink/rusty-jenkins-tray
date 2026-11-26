## Context

The worker measures time from a private monotonic epoch for pacing. Existing build details already format UTC timestamps in the desktop.

## Goals / Non-Goals

- Show when the worker finished the last qualifying check in the current session.
- Keep scheduling, cancellation, build metadata and settings storage outside the change.

## Decisions

- Capture UTC with the existing time library when the worker publishes a batch. Retain the monotonic completion time for scheduling.
- Save the timestamp in desktop state when the existing revision filter accepts a qualifying report. A cancellation or an empty selection cannot replace the timestamp. Failed reads are still checks.
- Use a small, readable label alongside search and permit that row to wrap. Match the UTC format used in build details. Keep the label absent until an actual check completes.

## Risks / Trade-offs

- The wall clock can change while the app is running. Show the system time captured for the accepted batch without feeding it back into scheduling.
- Batch time can be mistaken for proof of fresh data. Keep all existing status and failure text and describe the check-attempt semantics in the label tooltip.

## Migration Plan

No persisted data or preference changes are needed.
