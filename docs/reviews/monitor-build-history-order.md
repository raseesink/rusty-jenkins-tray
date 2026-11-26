# Monitor build history sorting

The original grid sorts the last build, success and failure columns by their dates. The monitor now offers those three newest-first sorts and its default order in a session-local selector. Sorting keeps the current controller groups, report, search, tray state and stable job keys.

The first widget test failed at the missing selector. It now checks each date field, ties, missing and unrepresentable dates, and a dated stale snapshot. It also verifies grouping, search and restoration of the default order without refreshing.

Review found two presentation gaps. Compact rows needed to show the date that determined their order, and the sort control took a second row at the standard window size. Regression checks now cover the visible dates, keyboard sorting with an open job, and the toolbar at 960×680 and 640×420 in both themes. Native macOS smoke previews used an isolated fixture build with three jobs and distinct build dates. [Light preview](../screenshots/monitor-sort-light.png) · [Dark preview](../screenshots/monitor-sort-dark.png).

The final macOS gate passed 580 executions, including native window and tray smoke. Production coverage reached 9,680/9,680 lines, 1,027/1,027 functions and 14,714/14,714 regions. Formatting, strict Clippy and the Windows GNU cross-check passed. Native Windows runtime for this revision remains open.
