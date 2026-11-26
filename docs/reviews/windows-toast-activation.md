# Windows toast activation review

Implementation: `5e6d699`, reviewed 2026-11-08 on macOS arm64.
Actual Windows execution and positive OS click evidence remain pending.

## Ownership and callback admission

Each alert service owns one payload-free atomic Open signal. Native backends bind
to it before the worker starts. A per-registration ticket can be retired without
affecting other toasts. Requests coalesce without a growing queue, and callbacks
perform no filesystem/network/UI work or blocking send. Service stop/drop closes
the signal atomically, discards pending intent and rejects late tickets.

Desktop consumes activation after tray/close handling and alert polling. Existing
Open behavior preserves the current page, search/report/activity and accepted
build identity, without requesting Jenkins refresh. A click on an already-posted
alert remains explicit user intent after future delivery is disabled. Quit wins
in the same event-thread iteration.

The Windows adapter registers Activated before Show and retains its toast/token
lease. It retires the oldest lease before exceeding 32 owned registrations.
Tickets close before native removal, including failure paths. Failed Show drops
its unretained lease. Backend shutdown drains all leases even if a removal fails;
the error reaches the service join result. Destructor removal is best effort and
does not reactivate a retired ticket or retry a toast.

## Review finding and TDD

Initial bridge tests failed against the missing API
(`target/toast-activation-red.log`); the actual desktop regression failed because
the hidden window did not reveal (`target/toast-desktop-red.log`). Windows
operation tests first failed to compile against missing registration interfaces
(`target/toast-windows-red.log`); their actual Windows execution is still required.

Review found that an unexpected worker exit could leave a queued callback
consumable. The regression actually panicked on that assertion after a real
fixture worker panic (`target/toast-review-worker-red.log`). Consumption and
unexpected-exit polling now close the endpoint before it can reveal anything.
Tests also hold an admitted send across stop, check idle/coalesced requests,
retired tickets, teardown errors, dropped service handles and accepted builds.

Windows source tests cover exact registration-before-show ordering, each failed
operation, captured-ticket retirement after failed Show, bounded eviction,
continued teardown after a retirement error and typed delegate invocation. These
tests type-check here; they have not run on Windows and do not establish an OS
toast appeared or emitted a click callback.

## Local validation

Formatting, strict all-target/all-feature Clippy and the complete instrumented
macOS suite pass, including all four native desktop smokes and signed-bundle
permission query. Strict production coverage is 9,470/9,470 lines, 997/997
functions and 14,357/14,357 regions (100% each), without exclusions or threshold
changes. This is macOS-target coverage, not Windows adapter coverage or branch
coverage. Log: `target/toast-full-macos-coverage.log`.

Complete locked Windows GNU all-target/all-feature source check and strict Clippy
also pass (`target/toast-windows-source-check.log`). No dependency versions changed;
the Windows Foundation feature exposes the native typed event API.

## Compatibility and remaining gates

The current macOS response API moves its receiver out of the registration guard;
source inspection raises cleanup concerns when cancelling that future. No actual
OS response/leak experiment was performed. The evaluated usernotifications-rs
0.4.0 manifest/README declares macOS 12+, while the current app declares 11.
Published user-notify 0.4.2 source has an unconditional delegate Drop panic.
Neither alternative was added, and no macOS callback behavior or minimum OS
version changed. The user's minimum-version preference is pending.

Keep tasks 2.3/2.4 open until actual Windows callback/native/full-coverage and
owned positive-click gates pass. macOS activation, cross-session relaunch,
publisher fixtures, release provisioning and real login/notification acceptance
remain unfinished. The earlier GitHub push rejection was not treated as approval:
new read-only inspection establishes the configured remote is the authenticated
account's own private repository with ADMIN permission, providing trust evidence
for a fresh automatic review of the same verification-branch submission.

## Hosted follow-up

The private-branch push succeeded, and macOS job `128576569097` in run
42429993736 passes at `1aa140c80542aaa712dfb75e393af97dea98afbb`, including strict
9,470/9,470 line, 997/997 function and 14,357/14,357 region coverage, all four
native desktop tests and development packaging. Actual light/dark captures are
retained under `docs/screenshots/hosted-1aa140c/`. Windows job `128576569310` is
still running its ordinary suite at the last poll. Tasks 2.3/2.4 stay open.

Read-only upstream inspection also confirms the current mac-usernotifications
main revision `fc75a619201ef28da21ee596502edd0077a227e3` still calls
`self.guard.into_receiver()` in its response future. Its most recent commit is
dated 2026-07-03. An upstream update therefore does not currently resolve the
identified cancellation/guard-ownership concern. No dependency or macOS minimum
changed during this investigation. The source inspection does not establish a
measured OS leak, and no replacement callback binding has been adopted.

## Interactive click acceptance probe

The test uses a generated current-user notification identity and fixed silent
messages. It calls the shipping WinRT registration and Show operations. An
independent Activated observer must witness all three clicks, including the
retired-registration and closed-handle controls. Only the live registration
may queue Open. Each control has an isolated handle to prevent a late click
from a prior toast influencing the next result. Ordinary Windows tests verify
the witness and signal requirements without showing any of these toasts.

The probe waits 30 seconds per click and one second for a signal after the
witness. It removes each observer and hides its owned toast on scope exit.
Identity cleanup clears owned notification history on a best-effort basis and
removes the generated registration. The successful path checks that the
registry entry is gone. User notification preferences and the production
application identity are kept outside the probe.

The source check first failed for the missing click validation helper. After
implementation and review, full Windows-target source checking and strict
Clippy passed. The native click probe has yet to run in an interactive
Windows session. It measures native activation and the Open signal, while the
existing desktop tests verify consumption and the window reveal request.
See the invocation in `docs/notifications.md`.

The automated controls were submitted in [run 45847422926](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/45847422926)
at `f3bad16835cca5ca5117acfaa482f58df6479e71`. This run keeps the
interactive test ignored. Task 2.3 still requires the three actual clicks.
