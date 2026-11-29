## Context

The original project reads `culprits[fullName]` for history builds. The Rust `BuildSummary` already decodes that field, but `JenkinsClient::snapshot` asks for it only on `lastBuild`. `JobDetails` already bounds and deduplicates latest-build names and presents history numbers and timestamps separately.

## Goals / Non-Goals

Restore the missing historical names in the grouped desktop monitor while keeping compact rows scannable and the polling budget stable.

## Decisions

- Extend the existing snapshot field selection for both history references and reuse `BuildSummary`. Reading the names in the existing request keeps the history and its names on the same observation and avoids a new request when opening details.
- Show history names in the keyboard-accessible Build details disclosure, grouped by outcome and bound to that history build number. Keep the short history summaries where they are in both layouts.
- Reuse the current safe display and distinct-name limits. Derive the values from the accepted snapshot, including retained stale values when the existing saved-snapshot warning is visible.

## Risks / Trade-offs

History data increases the response size. Request only the reported full names, keep the existing overall response bound, and bound names again for rendering. A successful or later build may have different names from the last failure, so test attribution with three distinct build references.
