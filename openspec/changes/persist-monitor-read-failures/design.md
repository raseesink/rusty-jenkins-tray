## Context

The desktop event loop already checks the request revision before using monitoring data or adding report totals to the memory-only support report. The native launcher holds settings ownership while it runs the journal writer and records the final lifecycle observation.

## Goals / Non-Goals

Reuse the existing journal lifecycle, ownership rules and retention limits. The persistent record carries only a fixed category. Error details and aggregate counts belong to the existing session views.

## Decisions

- Use the existing accepted-report branch and its failed-job count to drive a boolean failure-run state. An accepted complete all-success batch with at least one monitored job re-arms the observation. Cancelled batches can hold stale snapshots, and empty batches contain no successful reads.
- Extend the existing background writer. Keep one monitoring observation pending in the existing FIFO by acquiring an atomic slot before submission and releasing it when dequeued. The writer may also have one monitoring observation in progress. Terminal worker and tray observations retain their existing admission and FIFO ordering. A successful monitoring batch never touches the slot.
- Use one new allowlisted line in the existing format. Its restart classification matches the existing runtime failure categories. Retain the observation in memory if a write fails so that the next accepted record or final lifecycle write can persist it.
- Reuse the journal name in About and the documentation. Users can inspect the sidecar with a text editor.

## Risks / Trade-offs

The file indicates that monitoring encountered a failed read. It does not reconstruct the number of failed polls, the duration, or which monitored job failed. With slow storage, the pending observation can represent more than one run of failures. The previous app version treats the added category as unknown and can reset the journal on downgrade.

## Migration Plan

The new parser reads existing sidecars in place. Copy the sidecar before starting an older version if its history needs to be preserved.
