# macOS Notification Center delivery probe review

The new opt-in test stages an ad-hoc-signed executable with a fresh
bundle identifier and a distinct display name. The child checks the
active bundle identifier against the staged fixture before it calls any
notification API. The query-only entry point confirms the fresh
`NotDetermined` state. The interactive entry point requires an explicit
environment value and requests authorization for that identity only.

The probe uses the production notification builder and scheduling API.
The scheduling receipt must match the requested ID, and the delivered
list must contain the same ID before the deadline. The probe attempts
both exact-ID pending cancellation and delivered removal, then checks
both lists. Cleanup is attempted after a scheduling, lookup or deadline
failure. All probe operations use the signed fixture and Notification Center.

The initial failing tests reported a missing delivery check. Review
reproduced a false success when the exact ID returned at the deadline.
The fix rechecks elapsed time after the OS query. The tests now cover an
unrelated ID followed by the expected ID, a late exact ID, a scheduling
failure, an observation failure, a cleanup failure, and rejection of the
production bundle identity. The zero-timeout test no longer assumes the
host can schedule a first query within five milliseconds.

The signed fixture query passed with native macOS session access. The
default sandbox returned a nil notification settings object through the
OS callback, so the isolated fixture smoke runs separately from the
coverage script. Invoking the interactive entry point without the
opt-in value failed before bundle staging or permission access.
Running the signed query with one test thread also reproduced a fixture
result marker sharing a line with the harness status. The marker now
starts on its own line so the parent can verify the child completed.

Actual authorized delivery, banner visibility, audible presentation and
activation remain unverified. The [operator procedure](../notifications.md#macos-notification-center-delivery-check)
uses one silent request and waits for its Notification Center entry.
macOS may retain the fixture's entry in System Settings.

## Validation

The arm64 and Intel macOS gates each passed 710 executions, including
six existing native smokes. Both measured 100% of 11,672 production
lines, 1,240 functions and 17,792 regions. The Intel gate ran serially
under Rosetta. The signed fixture query passed separately. Formatting,
strict Clippy and OpenSpec validation passed.

The Windows x64 GNU LLVM checks passed, including strict Clippy and linking
the application and 67 test executables from the existing cross-build cache.
