## Context

The monitor currently filters and sorts report rows inside a scroll area, then builds every expanded job card on each UI pass. The current Build order control applies to both card layouts. The desktop processes worker results and tray actions on its UI loop, and currently schedules a repaint at every tray animation interval. The worker owns the Jenkins polling cadence.

## Goals / Non-Goals

**Goals**

Share the monitor's existing observations, action dispatch, and persistence across three layouts. Collect reproducible measurements that identify the costs of rendering large lists and running the desktop between polls.

**Non-Goals**

Changes to the Jenkins polling protocol, build actions, and notification policy are outside this change's scope.

## Decisions

- Build the Table with a header above a vertically virtualized body. Group headers and job rows occupy deterministic heights so the body can map scroll position to a visible range. The table uses five columns at the existing minimum window size, with clipped job names available in full on demand. A separately drawn header avoids discontinuities at controller boundaries and supports one sort state across all groups.
- Place the grouping control in the Table layout controls with By controller as the starting scope. All controllers flattens the matching jobs and includes controller identity in the Job cell so overlapping names remain distinguishable. Card layouts retain their own grouped order controls.
- Start Table in the usual job order. First header activation sorts Job and Status ascending and dates newest first. Further activation reverses the selected column. Sort a copy of the sequence in canonical job order using a stable comparison. Compare timestamp availability before direction so missing or unrepresentable dates always follow real dates. Use readable text for building, stuck, and stale states.
- Share the current view's matching rules and presentation inputs before rendering. Keep controller and job IDs based on endpoint and relative job URL so identity survives a sort, group change, or refresh. Preserve focus by job key, keeping or revealing a focused matching row through virtualization. Store open job actions and details by that same key.
- Add an optional layout value to the existing settings format. An explicit layout takes precedence. Version 1 and version 2 without a saved preference use Detailed, and version 2 with the earlier Compact flag uses Compact. Saving follows the existing settings-store error behavior, and unrelated preference changes retain the chosen layout.
- Measure an unmodified release build before touching scheduling or legacy rendering. Use the same workload and report protocol after the change. Inspect repaint scheduling and offscreen work separately when the measurements identify a cost. Keep worker event delivery, native actions and the build animation responsive during any scheduling changes.

## Risks / Trade-offs

- Viewport-only rendering can lose an ordinary widget's focus when its row moves. Carry the focused key independent of the visible range and scope per-row widget IDs by that key.
- Long names or controller labels can exceed the available width. Keep column widths bounded at 640 points and offer the full name via job details or a tooltip.
- Refresh and redraw frequency can confound idle and sustained timing. Record viewport state, poll count, sample interval, release binary identity, workload phase and renderer with each run.

## Migration Plan

Continue reading the original version 1 and version 2 documents with their previous defaults. Write the new layout through the same atomic settings path used by the existing Compact preference. A rollback to a binary with the earlier strict settings reader requires restoring a pre-change settings copy or removing the new layout field and restoring the previous Compact value.
