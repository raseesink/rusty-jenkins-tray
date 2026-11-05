# Rich build details review

## Scope

Reviewed snapshot tree/DTO compatibility, nullable plugin metadata, estimate conversion, UTC/duration limits, raw versus acknowledged/stale presentation, bounded literal rendering, per-job disclosure, tooltip data and keyboard activation. Inspected actual expanded light/dark fixture-window captures; temporary preview sources were removed.

## Findings and fixes

- Exported Jenkins timestamp means scheduling time, not necessarily executor start. Added a failing regression using different timestamp/startTimeInMillis values, changed the detail label from Started to Scheduled and corrected planning/docs. Source: https://javadoc.jenkins.io/hudson/model/Run.html#getTimestamp() and getStartTimeInMillis().
- Truncating a long upstream project label could hide the observed upstream build number. Added a failing Unicode/u64 boundary regression; cause formatting now reserves space for its numeric suffix before truncating the label.
- History text was too small in the initial native preview. It now uses normal body labels and wraps naturally; refreshed captures show the final UI.

## Evidence

HTTP tests verify one snapshot request with last-build provenance only, nullable/unknown plugin metadata, invalid known types and negative/null/zero/u64-boundary estimates. Pure presentation tests verify absent/stale/running states, literal markup/control sanitation, deduplication/list limits, truncation, epoch/out-of-range UTC and duration arithmetic. Widget tests verify history, Enter disclosure, independent job state, acknowledgement independence and tooltips without extra refreshes.

Formatting and strict Clippy pass. The clean suite passes with 208 test executions, including real macOS window/tray smoke and signed query-only notification checks. Production coverage is 5534/5534 regions, 404/404 functions and 3766/3766 lines (100% each); branch coverage is not measured. No production-source exclusions are introduced. Preview reads only local fixture data, with no Jenkins, user settings, credentials or native alert delivery.

## Limits

No live Jenkins or Windows runtime was exercised in this cycle. UTC times deliberately show scheduling timestamps; reported running duration is not extrapolated elapsed time. Culprits are Jenkins metadata, not a responsibility determination. Markup is displayed literally, and long metadata is explicitly truncated; browser actions remain available for full investigation. Plugin-specific claims/progress and local-time preferences remain follow-up work.
