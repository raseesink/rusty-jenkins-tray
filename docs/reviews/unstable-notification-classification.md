# Unstable notification classification

Build activity settings now offers an opt-in classification rule for unstable
builds. It applies the current choice to both sides of a new completion
transition, and the event retains its original Jenkins result. Existing
settings default to the distinct unstable categories.

The first tests failed on the missing setting and widget, and the legacy
import regression failed when decoding the original value. The settings,
transition and import tests now cover keyboard activation, failed writes,
muted events, repeated observations, both source formats and explicit
preference replacement that preserves local recording and mute choices.

Review found that the general preference update path invalidated an alert
waiting for permission. A classification-only save now uses the local update
path that preserves accepted work and requests no new Jenkins refresh.

The macOS gate passed 596 test executions, including native smoke, with
100% production coverage across 9,804 lines, 1,039 functions and 14,902
regions. Formatting, strict Clippy and Windows GNU source checks passed.
