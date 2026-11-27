# Monitor queue state

Both monitor layouts show queued work alongside the last build result and
running activity. A readable Jenkins reason appears as bounded plain text.
Queue cancellation still uses the separately validated item ID.

Review found that a non-string reason could invalidate the whole job snapshot
and that a cancelled report could still show a stuck badge in a job row. The
HTTP regression covers malformed optional reasons alongside a valid queue ID.
Widget regressions cover the cancelled badge, bounded Unicode, control
characters, and a running job with separate queued work in both layouts.

The disposable Jenkins core suite passed, including observed-ID queue
cancellation against Jenkins 2.580.2. The queue cue itself was verified with
widget fixtures. The macOS gate passed 588 test executions, including the
native window and tray smoke tests. Production coverage was 100% across 9,703
lines, 1,029 functions and 14,758 regions. Formatting, strict Clippy and
Windows GNU source checks passed. Native Windows execution remains open for
this revision.
