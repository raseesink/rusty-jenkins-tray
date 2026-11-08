# Reopen existing session review

Implementation: `75e5fe9`, reviewed 2026-11-08 on macOS arm64.

## Contract and ownership

A foreground duplicate now queues a settings-scoped Open request and exits without
reading configuration, opening the vault or creating another monitor/native
session. Background duplicates remain silent. Requests coalesce in a fixed empty
sidecar and carry no URLs, commands or credentials. Reserved-name checks prevent
another cooperating settings writer from replacing that mailbox. Alias resolution
uses the same settings identity as exclusive ownership.

Review traced create-new submission, no-follow metadata inspection, rejected
nonempty/directory/symlink conflicts, missing-marker races and explicit filesystem
errors. Existing artifact contents/targets are preserved in the supported
cooperating-process model; hostile external path replacement and hard-link aliases
remain outside that model, as documented for ownership. A request can outlive an
owner deliberately: the next session for the same settings can consume that
idempotent reveal intent. No build/action or configuration payload can be replayed.

The native app polls only its owned target and delegates to existing Open behavior.
It preserves the current page, report, search and polling revision. A mailbox
failure reveals a fixed redacted error once and disables polling without releasing
the outside guard; normal tray and monitoring continue. The guard remains outside
the native event loop through service teardown as well as referenced by the app.
Fixture smoke sessions still use no real ownership or activation artifact.

## Review fix and regressions

The new same-callback regression actually failed: an Open request was processed
before a pending tray Quit. Native logic now drains normal tray/terminal actions
first, so Quit wins before any reveal. The request is left unconsumed, no window
reopens and no new services start. Red log: `target/reopen-priority-red.log`.
Initial missing mailbox API failures are retained in `target/reopen-red.log`.

The older executable duplicate test was updated to the new contract: successful
foreground submission is distinguished from silent background exit, and both
still bypass invalid private configuration. Real child-process tests verify
coalescing, independent targets, equivalent aliases and recovery. Injected
create/stat/remove failures and an actual unwritable-directory submission verify
failure without false success, settings mutation or ownership loss. Public error
formatting and repeated alias requests have direct regressions.

## Validation and limits

Formatting and strict all-target/all-feature Clippy pass. The complete
instrumented macOS suite passes, including all four native desktop tests and the
signed-bundle alert permission query. The additional native test launches an
owned empty-settings background process, submits a foreground duplicate, observes
consumption by the real event loop, proves continued exclusive ownership, then
kills/reaps its owned processes and proves ownership release. It contacts no
Jenkins controller and uses no user settings or credentials. The existing
foreground/background/prepared signed-bundle smokes also pass.

The initial strict report exposed insufficient boundary coverage. The filesystem
seam now uses the same dynamic dispatch pattern as the existing ownership seam;
real storage failure, public errors and aliased-coalescing regressions cover the
remaining cases. For the unchanged final production source, the complete
suite/native run plus those targeted instrumented regressions reports
9,414/9,414 lines, 986/986 functions and 14,284/14,284 regions (100% each), with
no source exclusions or threshold changes. Branch coverage is not measured.
Logs: `target/reopen-full-coverage.log`, `reopen-real-storage-failure.log`,
`reopen-reviewed-boundary.log` and `reopen-final-coverage.log`.

Complete locked Windows GNU all-target/all-feature check and strict Clippy pass
(`target/reopen-windows-source-check.log`). This does not execute Windows code.
Submission/consumption and native focus commands are not proof the OS physically
granted focus. Actual Windows Wgpu/native/full coverage/extracted-package gates,
positive publisher fixtures, login sessions and notification activation/relaunch
remain separate unfinished work. No GitHub source submission was retried.
