## Context

See proposal.md for motivation. BuildSummary already retains timing, descriptions and last-success/failure references; desktop cards currently expose only Last build #. The original JenkinsTray reads causes/culprits and build timing. Current Jenkins Cause documentation locates causes on CauseAction. Existing DTO use sites deserialize JSON rather than constructing BuildSummary literals, so additive optional fields keep fixtures compatible.

## Goals / Non-Goals

**Goals:** Useful visible history and expandable details with no extra requests, safe bounded rendering and pure formatting tests.

**Non-Goals:** Build-claim plugins, progress predictions/elapsed timers, local-time preferences, change-set browsing, or new navigation targets from API-provided URLs.

## Decisions

- Extend the lastBuild tree only with culprits[fullName] and actions[causes[shortDescription,userName,upstreamProject,upstreamBuild]]. Existing history queries remain compact. Add typed optional cause/person fields and nullable list/entry handling; reject incompatible non-null known field types. Convert negative/out-of-u64 estimatedDuration to absence while preserving valid nonnegative values.
- Add desktop::details with a pure JobDetails presentation value and rendering helper. Keep Last build # and raw status/actions, add compact always-visible history rows and a collapsed-by-default detail section. Attach its bounded lines as a status tooltip. Stable job-key UI scope keeps independent disclosure state.
- Use the already-locked time crate for checked epoch-millisecond UTC conversion; construct readable UTC text from calendar components without fallible format patterns. Label exported timestamp as scheduling time, not executor start (Run.getTimestamp versus getStartTimeInMillis). Preserve an upstream build number when truncating its project label. Format durations arithmetically with no wall-clock dependency or extrapolation. Zero duration is real data; zero/missing estimate is unavailable.
- Render literal egui labels with replaced controls, Unicode-safe limits and explicit omission indicators. Deduplicate cause/name lists in source order, bounded to ten entries. Cause fallback uses user name then upstream project/build; no plugin-specific graph traversal. Culprits are labelled as Jenkins metadata rather than an assertion of responsibility.

## Risks / Trade-offs

- [Plugin-specific metadata is absent or shaped differently] → tolerate missing/null fields and unrelated actions; retain explicit payload errors for wrong known types; verify fixtures, state live-controller limit.
- [Large metadata makes cards unwieldy] → bounded lists/text and collapsed details, with browser actions retained for fuller investigation.
- [UTC differs from users' local time] → label UTC explicitly; local-time choice remains preference work.

## Migration Plan

No persisted schema changes. Rollback removes optional read fields and detail UI without affecting settings, vault or notification history.
