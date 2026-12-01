# Persistent monitoring read failure review

The original Windows tray used a rolling log under AppData. Rusty Jenkins
Tray now retains the fixed `monitoring read failed` record in the journal
beside settings. Report admission uses the same revision check as the monitor.
A successful, nonempty current batch re-arms the record. Cancelled, obsolete
and empty batches leave the failure-run state alone.

The first tests reproduced a desktop report that never reached disk and a
restart that discarded a valid history containing the new category. Review
found that different reports tested within one frame could share the waiting
slot, obscuring an incorrect admission or re-arm. The test now inserts a
marker through the same writer after each case. Each of three mutation runs
removed one guard for obsolete, cancelled or empty reports and failed the
test. The earlier terminal-failure test now drains any initial fixture
report before checking the order of worker and tray failures.

The desktop submits a fixed category using the existing background writer.
A stalled receiver test verifies that failure, success and another failure
preserve the first waiting record and coalesce later pending failures.
Terminal records retain their order even while polling continues. A temporary
storage failure test verifies that a subsequent successful terminal write
retains the accepted monitoring observation. The parser retains old
categories, recognizes unfinished sessions and keeps the latest 64 records
at the boundary. The tests reject a diagnostic line with appended HTTP
details and compare the entire file against fixed categories.

The first strict coverage run showed one region missing in the launcher’s
generic writer closure. The writer now has one non-generic implementation
shared by the native launcher and the tests.

## Native verification

The arm64 app and the Intel app under Rosetta each launched in the background
with temporary settings and a loopback controller returning 401, 401, 200
and 401. The journal preserved its seeded lifecycle history and contained
exactly two monitoring records after the fourth response. After terminating
the owned test process, a new launch preserved that history and added
`previous session incomplete` before its startup. The exact file comparisons
excluded the fixture's labels, paths, response data and HTTP status.

## Final validation

The arm64 and Intel macOS suites each passed 706 executions, including six
native smokes. Both measured 100% of the 11,665 production lines, 1,240
functions and 17,788 regions. The Intel native smokes ran serially after a
concurrent run timed out waiting for the duplicate foreground reveal.
Formatting, strict Clippy and strict OpenSpec validation passed.

The Windows x64 GNU LLVM checks passed, including strict Clippy and linking
the application and 67 test executables. Interactive Windows behavior,
positive system notification delivery and publisher-signed update acceptance
remain pending.
