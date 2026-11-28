# Monitor problems filter review

The filter reuses the monitor's raw job status and queue visibility. The widget
tests show failed, unstable, indeterminate, stale, and currently stuck jobs in
both layouts, including failures acknowledged for tray health. They exercise
keyboard activation at minimum width, case-insensitive search, group disclosure
restoration, and retained polling and tray state. A cancelled report can no
longer qualify a job solely by its old queue observation.

The initial implementation widened the toolbar and changed the search-only
feedback during startup. The corrected toolbar fits at standard width in both
native fixture themes and the existing acknowledgement interactions pass.
Review also reproduced an incorrect empty message when a settings change pruned
all jobs from a prior report. The monitor now waits for observations from the
replacement selection, as verified by a regression test through Settings.

The reviewed desktop suite passed all 166 ordinary widget tests. Formatting,
strict Clippy and the Windows x64 cross-build passed. The cross-build linked the
app and all 66 test executables. An interactive Windows session is still needed
for runtime acceptance.

Apple silicon and Intel macOS under Rosetta each passed 657 test executions,
including the native gates. Each covered all 10,885 lines, 1,159 functions,
and 16,608 regions. The native previews show the control at its startup
setting. The widget fixtures exercise the active filter.
