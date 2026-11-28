# Monitor job context menu

The first widget test failed because secondary click on a collapsed compact
title did not expose its console action. Both layouts now share the card
controls, availability checks and typed command dispatch with the popup.
Keyboard tests navigate from a focused title to the existing exact-build
abort confirmation. Compact rows keep their disclosure state.

Review found that Escape left keyboard focus unassigned after dismissing
the popup. It now returns focus to the owning title. The menu also closes
when its job is filtered or scrolled away, and desktop navigation discards
commands before dispatch. Tests cover same-frame tray navigation, Hide and
Quit alongside a queued menu selection. Browser links continue to use the
existing validated destinations.

Build admission now also rejects Run while an abort or queue cancellation
confirmation is open. This covers commands collected in the same frame
and callers of the shared build entry point. Tests check both confirmation
types without submitting a Jenkins request.

The clean macOS gate passed 623 executions, including the native window and
tray fixtures, with 100% of 10,276 production lines, 1,092 functions and
15,578 regions covered. Formatting, strict Clippy and Windows GNU
compilation and Clippy passed. Menu gesture tests drive the widget event
pipeline, and native Windows input remains unverified for this revision.
