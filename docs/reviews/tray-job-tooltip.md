# Tray job tooltip

The first regression tests failed because the tray adapter received only
aggregate health and elapsed time. The tray now sends whichever fields
changed. A new affected job with the same aggregate health updates text
alone, and an animation tick leaves unchanged text alone.

Review reproduced a ranking error when two tied jobs preceded a higher
ranked job. Rotating the bounded candidate list preserves the earlier tie.
The formatter replaces Unicode line separators and directional controls
in job paths and budgets the remaining UTF-16 space for whole characters
and ellipses. The aggregate header and omitted count remain readable.

The tests also cover acknowledged jobs, read errors, worker failure,
cancelled and obsolete batches, and a tooltip-only tray failure that
reveals a hidden window.

The clean macOS gate passed 617 executions, including the native tray and
window smoke, with full coverage of 10,175 production lines, 1,081 functions
and 15,454 regions. Formatting, strict Clippy, and Windows GNU compilation
and Clippy passed. The smoke verifies native setter calls and fixture
lifecycle. OS-rendered hover text and native Windows execution remain
unverified for this revision.
