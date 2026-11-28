## Context

The tray icon and tooltip currently share one update keyed on aggregate status and animation frame. A change to the affected job identity can leave both keys unchanged.

## Goals / Non-Goals

Keep native installs independent while deriving both views from the same effective statuses.

## Decisions

Expose an iterator of job observations with effective status from the existing notification policy. In the tray tick, keep the leading two candidates while aggregating status in one pass. Preserve report order for ties. Truncate only path text within the remaining UTF-16 capacity after reserving status labels and the omitted count.

Send a native update containing just the changed frame and tooltip fields. Native installation applies icon first when both change and preserves the current error recovery.

## Risks / Trade-offs

Hover text varies by platform and available system space. Test actual payload admission on macOS and cross-check the Windows adapter. Use a conservative shared length limit that leaves the Windows terminator slot available.

## Migration Plan

No settings migration is required.
