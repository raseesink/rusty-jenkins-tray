## Context

Both layouts share a controller-grouped rendering path. Name search exposes matching rows inside collapsed groups without changing disclosure. Polling, tray policy and acknowledgement already retain raw and effective job state separately.

## Goals / Non-Goals

Help users find problem rows from the current report. The filter is session-local like build sort and does not change job selection or background work.

## Decisions

- Place a labelled checkbox by search. Match the raw observed severity starting at indeterminate and include current stuck queue state. Ordinary successful activity, disabled, aborted and unknown results stay outside the filter unless their read fails.
- Reuse the existing filtered-group presentation. The monitor's keyboard, context actions and compact disclosure for visible rows keep working.
- Use filter-specific empty text only when a report has actual job observations. Preserve the connecting state while waiting for a first report.

## Risks / Trade-offs

An acknowledgement can resolve the tray signal while the job remains visible in the filter. This preserves the raw status model documented for the monitor.
