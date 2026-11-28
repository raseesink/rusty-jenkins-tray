# Monitor status badge review

The first widget test failed because both layouts used the aggregate
tooltip text for each row. The implementation gives the result and activity
a tinted badge and keeps the global status and native tray wording.
The test checks the raw running failure before and after acknowledgement
in both layouts and both themes at the minimum supported window size.

Review reproduced a badge without navigable text runs. The badge now
reserves its padded width in the wrapping layout and draws the standard
label inside the frame. Regression tests inspect the accessibility tree,
scroll to a badge beside a long compact title, and hover for observed build
details in each layout. Palette tests check the actual badge background
against the text for every Jenkins result in both themes.

The native macOS fixture captured a running failure and a successful result
in [light](../screenshots/monitor-status-badges-light.png) and
[dark](../screenshots/monitor-status-badges-dark.png).

Formatting, strict Clippy and Windows GNU source checks passed. Apple
silicon passed 650 test executions including the native smoke suite, with
all 10,785 lines, 1,146 functions and 16,435 regions covered.
The Intel macOS gate under Rosetta passed the same 650 tests and 100%
coverage counts in a separate build and report.
