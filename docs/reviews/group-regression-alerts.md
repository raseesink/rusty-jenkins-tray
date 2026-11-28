# Grouped regression alerts review

The desktop queues one regression summary when an accepted refresh emits at
least two eligible regressions. It shows the total, two controller/job/build
previews and the number of further regressions. Other event kinds still send
individual alerts. Recent activity retains each accepted event independently.

The first desktop worker test reproduced four native requests for three
regressions and a recovery. The new behavior sends two requests for that
refresh. Review then reproduced long folder paths hiding job names. Previews
now keep the end of the path and cut only at UTF-8 character boundaries.

The worker fixture also verifies that acknowledged, stale and repeated
observations do not inflate the summary. A different refresh sends its own
single-job alert. A matching custom WAV plays once for each eligible refresh
and silences its banners. The Windows XML rendering retains escaping.

The full macOS gate passed 633 test executions, including native smoke, with
100% coverage of 10,514 lines, 1,118 functions and 15,912 regions. Formatting,
strict Clippy, Windows GNU source checks and the PowerShell acceptance-runner
contract passed. Positive banner presentation and current-revision native
Windows execution remain open.
