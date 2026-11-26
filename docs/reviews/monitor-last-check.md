# Monitor last-check review

The original Jenkins Tray displays Last check in its main window status bar.
Rusty Jenkins Tray places the latest completed check beside search and uses UTC,
consistent with build details. The worker attaches a completion timestamp before
publication while the existing monotonic timer still controls scheduling.

The new desktop test initially failed against the missing timestamp in the
worker envelope. It now exercises the real monitor widgets at 640 × 420 points
in both themes. It checks delayed acceptance of a fixed time, initial and later
cancellation, obsolete and empty reports, a completed batch with a stale read,
and retention after worker failure. The real worker timer test checks that the
timestamp falls inside the batch's wall-clock window and that the next batch
still waits 15 seconds from completion.

Review changed the envelope to carry `UtcDateTime` directly. This lets the
shared build and polling timestamp formatter represent UTC without a separate
offset conversion. It also added initial cancellation and worker failure
regressions. Existing worker revision admission, raw status and job errors
continue to drive the monitor independently of the check time.

Formatting and strict all-target, all-feature Clippy pass. The full instrumented
macOS suite, four native desktop smokes and signed-bundle permission query pass
with 9,487/9,487 lines, 998/998 functions and 14,378/14,378 regions. No source
exclusions or threshold changes were introduced. The Windows GNU all-target,
all-feature source check and strict Clippy pass.

Both actual macOS smoke captures were inspected. The time is visible beside
search and fits on a single row at the capture size. The widget test verifies
the label fits at the minimum size. Hosted Windows verification is tracked
separately.

- [Light monitor](../screenshots/monitor-last-check-light.png)
- [Dark monitor](../screenshots/monitor-last-check-dark.png)

[Hosted run 45843514734](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/45843514734)
was submitted at archived revision `d95561ed3878b8241afefc701757539db94f6255`.
Its Windows job is `139991098106` and its macOS job is `139991098567`.

Hosted macOS job `139991098567` passed the ordinary tests, native credentials,
instrumented native smokes, coverage and development packaging. The downloaded
artifact independently confirms 9,487/9,487 lines, 998/998 functions and
14,378/14,378 regions across 68 production files and contains both viewport
captures. At this checkpoint the Windows job is still running ordinary tests.

Hosted Windows job `139991098106` also passed at `d95561e`. The downloaded
report confirms 9,660/9,660 lines, 1,026/1,026 functions and 14,634/14,634
regions across 69 files. The extracted static-CRT development ZIP passed
native smoke, and its light capture shows Last check alongside search.
The ZIP SHA-256 is
`1b447cb2deaa86f3ae2ae432e828facf15873e10020e35103025f151e3416de4`.
