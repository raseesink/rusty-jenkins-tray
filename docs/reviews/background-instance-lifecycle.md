# Background startup and instance ownership review

Reviewed settings identity, OS lock lifetime, duplicate admission, bundle validation and hidden native startup against the OpenSpec artifacts and existing configuration/tray contracts.

## Reproduced review findings

1. A settings target could name another session's `.instance.lock` artifact. Because settings persistence uses atomic replacement, admitting that target as a second configuration could replace a live lock inode. `ownership_artifacts_cannot_be_configuration_targets_of_another_session` failed before correction. Resolved filenames ending in `.instance.lock`, ignoring ASCII case and including symlink aliases, are now reserved and rejected before creating an additional lock or opening a settings writer.
2. A duplicate background launch with `--require-bundle` could exit successfully before checking its required identity. `bundle_requirement_is_checked_before_duplicate_exit_or_ownership_creation` reproduced that success from an unbundled executable. Identity now validates before ownership creation or duplicate admission; the regression also verifies an unoccupied failed launch leaves no artifact or settings file.

The delta scenarios and design record both corrections. No unresolved production findings remain within this cycle.

## Verification evidence

- Tests failed first for missing ownership, background option and duplicate outcome APIs.
- Actual file/child-process tests verify contention, independent targets, relative/dot/symlink identities, content/artifact preservation, root/invalid/overlong/read-only failures and reacquisition after killing an owning child. Executable regressions use deliberately invalid configuration to prove duplicate admission happens before parsing or native service creation.
- Verification observed delayed reacquisition after guard drop while child-process tests ran in parallel. Normal drop now explicitly unlocks before closing; five repeated instrumented process-test runs passed afterward. Abrupt process termination still relies on OS cleanup and is tested separately. The protocol uses [Rust's file locks](https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock), rather than persistent PID state.
- Headless launcher tests exercise ownership across the event loop and release after an injected graphics error, missing settings location and explicit bundle rejection. Headless native tests exercise both visibility modes, initial-hidden smoke evidence, same-session Open and later tray-failure reveal. Fixture smoke bypasses real settings, credentials and instance artifacts.
- Real macOS foreground, background and signed-bundle smoke exercise the production executable, native tray animation, own-window captures, hide/reopen and shutdown. The background test has its own temporary capture directory. No login/startup registration was performed.
- The exact final ownership module compiles for `x86_64-pc-windows-gnu`. This is module compilation only; full-app Windows runtime and Windows OS locking behavior remain unverified locally.

Final clean gate totals are recorded in `docs/validation.md`. Production coverage includes the executable, launcher, ownership guard and native adapter without source exclusions; branch coverage is not measured. Normal test helpers follow the repository's existing `tests/support/` layout.

## Follow-up

Implement explicit per-user registration with stable installed/portable path identity and saved `--config`, using background mode and this ownership protocol. Keep OS configuration state distinct from proof of actual login execution or OS permission. Cross-process focus/IPC, external editors, hostile path replacement, hard-link aliases and unsupported network-locking semantics remain outside this cycle.
