# Project picker navigation review

Saved controllers with zero monitored jobs now offer **Choose projects** on
the monitor. The card carries the saved controller address and the accessible
button name includes the controller display name. When Settings can accept the
action, it opens the corresponding picker and brings project search into view
and focus. Discovery and durable selection still use the existing picker.

Review found that reopening the already selected controller reset its unsaved
connection fields and project search. The shortcut now reuses that selection
and only requests focus. Switching to a different controller still uses the
existing controller selection and discovery path.

Widget tests exercise two controller contexts, keyboard activation and focus at
640 × 420, unavailable Settings, reopening with an unsaved URL and name, and
returning without changes to the saved settings or polling revision.

Windows verification at `363de1d` passed strict Clippy, 680 ordinary tests,
four native desktop smokes, one audio smoke, and four Credential Manager
smokes. LLVM measured 11,531 of 11,531 lines, 1,232 of 1,232 functions,
and 17,557 of 17,557 regions. The shared widgets were exercised on Windows.
This revision still needs a native macOS run.
