# Compact monitor review

Compact view starts off and lasts for the current session. The view uses the same server grouping, project identity, search and status as the detailed cards. The closed job row shows build observations and command feedback. Its title is a keyboard-accessible toggle that opens the existing actions, history and details.

The initial widget tests failed at the missing Compact view control. They now verify minimum-window presentation in both themes, keyboard and mouse disclosure, state preservation, and visible command feedback after closing the row. Review reproduced stale disclosure when an open job disappeared and returned within one tick. The implementation now clears it when an accepted report or saved selection removes the job. A second test covers durable removal and later reselection. The final focused tests passed.

The local macOS Rust gate passed 577 test executions, including the explicit native smoke tests. Production coverage passed at 9,624/9,624 lines, 1,016/1,016 functions and 14,625/14,625 regions. Formatting, strict Clippy and Windows GNU source and test checks passed. The compact view still needs a native Windows run on the current revision.

The native macOS previews use an isolated build that starts Compact view with extra fixture jobs. The captured window shows seven fully visible compact rows at the normal smoke viewport size. The standard app keeps the detailed startup layout. [Light preview](../screenshots/compact-monitor-light.png) · [Dark preview](../screenshots/compact-monitor-dark.png).
