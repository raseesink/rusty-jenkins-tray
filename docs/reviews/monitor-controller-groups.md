# Collapsible monitor controller groups

Both layouts now start with controller groups expanded. Each group remembers
its own disclosure state for the session. Search reveals matching jobs and
clearing it restores the prior disclosure state.

The first widget test failed because the monitor had static headings. It now
verifies independent disclosure for duplicate display names, keyboard focus
at the minimum size, both layouts, search restoration and a collapsed monitor
that keeps its group headings. Additional tests verify that readding a removed
endpoint starts expanded and an accepted build still finishes while collapsed.

Review found that the heading reported its expanded state but ignored the
explicit requests that assistive technology can send. The regression injects
Expand and Collapse events and verifies that repeated requests keep the chosen
state. Native Windows screen-reader execution remains open for this revision.

The first full run found that standard button padding pushed a previously
visible compact row below the minimum-height viewport. The heading now uses
compact vertical padding, and the existing two-row minimum-window test passes.
Native macOS fixture captures showed the expanded heading and controller
address in both light and dark mode.

The final macOS gate passed 593 test executions, including native smoke.
Production coverage was 100% across 9,763 lines, 1,036 functions and 14,875
regions. Formatting, strict Clippy and Windows GNU source checks passed.
