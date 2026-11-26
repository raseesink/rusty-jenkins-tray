# Windows callback lifetime verification review

## Evidence and implementation

Proposal commit: `24d74d3`. Implementation commit: `d2c37ef`.
See the terminal Windows results in `hosted-platform-verification.md` for the
actual failing strict gate that prompted this technical cycle.

The new Windows tests first fail source checking because `ToastEvents` is
missing (`/tmp/rjt-callback-red.log`). Shipping add/remove token ownership now
uses the same generic `NativeRegistration` constructor and retirement code for
real WinRT objects and injected failures. Tests assert registration failure
retires a retained delegate, ticket retirement precedes removal, failed removal
is attempted once, repeated explicit retirement is safe, and Drop retires a
live ticket. A separate test creates actual WinRT XML/toast objects and adds and
removes real event tokens without showing a toast, sound, identity registration
or controller access. These Windows tests require actual Windows execution;
local cross-checking does not establish their runtime success.

The invalid settings-path regression now runs independently of Unix alias
coverage. Coverage tooling exports JSON and annotated source before the strict
report, allowing failed Windows thresholds to identify exact missing regions.
CI's existing always-uploaded diagnostic artifact includes those reports.

## Review finding and fix

An early failed suite could leave previous-run reports for upload, misleading
revision attribution. A disposable shell fixture reproduced retained stale JSON
after cargo clean failed. The script now removes its generated `target/coverage`
directory before starting. The fixture then passes for success and failures at
clean, desktop smoke, JSON export, text export and strict thresholds, preserving
the exact injected nonzero status and leaving no stale report. `bash -n` passes.

Reviewed token ownership and callback threading: native delegates stay owned by
WinRT; no unsafe Send implementation was added. The test retaining a delegate
uses thread-local storage, keeping its COM interface on the test thread. Tickets
are closed before failed removal; consumed tokens prevent retry on Drop. No
permission behavior, product action or dependency changed.

## Gates and limits

Formatting and strict all-target/all-feature local Clippy pass. Complete local
instrumented tests, four native desktop smokes and signed-bundle permission
query pass. Production coverage is 9,470/9,470 lines, 997/997 functions and
14,357/14,357 regions (100%, no exclusions; branch coverage is not claimed).
The Windows GNU full-project/all-target/all-feature source check and strict
Clippy pass with the verified local llvm-mingw compiler. Local reports/logs:
`target/coverage/`, `/tmp/rjt-callback-coverage.log`,
`/tmp/rjt-callback-report.log`, `/tmp/rjt-callback-check.log`.

Actual hosted Windows runtime/coverage and extracted static-CRT package gates
remain pending for this implementation. Keep this change active. Actual
positive toast click delivery, macOS activation, cross-session relaunch,
publisher-signed fixtures, public distribution and login sessions remain their
own incomplete requirements. This technical change deliberately has no spec
delta; it cannot close the parent toast activation acceptance by itself.

## Submitted verification handle

The approved existing private verification branch now points to exact reviewed
revision `6147c542c0d505662f1b2cd1ad4e27fe433c41e8`.
[Run 42978901985](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/42978901985)
is confirmed live: macOS job `130384385019` is installing coverage tooling and
Windows job `130384385147` is setting up its toolchain at the first poll.
Follow these handles; neither job is terminal yet. The remote default branch
was not changed. Archive remains pending actual gates.

## Hosted macOS acceptance at 6147c54

Job `130384385019` in run 42978901985 completed successfully. Its direct
completed-job log was downloaded to `target/hosted-42978901985-macos.log`
while Windows job `130384385147` remains live. Ordinary tests, native vault,
four instrumented desktop smokes, signed-bundle query, strict coverage and
development packaging/upload pass. The retained artifact's coverage JSON was
parsed independently: all 68 production files contribute to 9,470/9,470 lines,
997/997 functions and 14,357/14,357 regions; there are no uncovered regions.
JSON and annotated-source diagnostic artifacts are present as designed.

Artifact `desktop-smoke-macos-latest`, id `13836424504`, is 1,025,115 bytes;
SHA-256 `f639b30bd9df6b68b3003ab91bfc1df0fb3a526c89fc99141a818eb9283140d5`.
Downloaded diagnostics and light/dark viewport captures are under
`target/hosted-42978901985-macos/`. The actual light capture was visually
inspected: typography, grouped cards, theme control and status/actions render
correctly. The artifact also contains the dark capture. Existing tracked
hosted captures remain in `docs/screenshots/hosted-1aa140c/`.

Artifact `RustyJenkinsTray-macos-dev`, id `13836926361`, is 16,971,327 bytes;
SHA-256 `8bda920e92b5dfbd795944495f6f4961cc6a255a86425557694d94015947bc73`.
This is development packaging, not proof of approved publisher identity or a
public release. Windows callback execution/coverage/package acceptance remains
pending; tasks 1.1 and 2.2 stay open.

## Actual Windows ordinary-suite checkpoint

Job `130384385147` reports `cargo test --all-features --locked` completed with
success at 2026-11-11T07:40:28Z on exact revision
`6147c542c0d505662f1b2cd1ad4e27fe433c41e8`; its separate native credential step
passed at 07:40:32Z. The reviewed revision contains both new event-token tests
as ordinary unignored Windows library tests, included by that unfiltered suite:
`actual_winrt_event_tokens_are_removed_without_showing_a_notification` and
`native_event_lease_retires_before_removal_and_never_retries_failed_removal`.
Together with complete Windows source/Clippy checks, this completes task 1.1.
The completed job's detailed log will be retained once GitHub exposes it;
requesting it while coverage is running returns 404.

Task 2.2 remains open: instrumented/native coverage and extracted static-CRT
package acceptance are still executing/pending. Passing WinRT add/remove and
programmatic delegate checks does not establish positive OS toast click delivery.

## Terminal Windows result and coverage follow-up

[Windows job 130384385147](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/42978901985/job/130384385147)
at `6147c54` passed strict Clippy, the ordinary and instrumented WinRT tests,
the native credential round trip, all three native desktop smokes and the
isolated Wgpu probe. The required strict report failed with 9,641/9,641 lines,
1,024/1,024 functions and 14,609/14,611 regions (99.99%). The package steps
were skipped. Artifact 13837024739 (SHA-256
`4332ab7da8588bef078c05e070578d1d38d022dcee4932e145c333173cfeb12e`)
contains the coverage JSON, source annotations and both viewport captures.
The downloaded light capture shows the grouped monitor, toolbar and distinct
failed/building and successful status text.

The follow-up uses the failed hosted coverage report as its red evidence.
The two remaining regions are the `?` in the WinRT adapter's boxed return
and the duplicate-marker success in the library unit-test copy of `submit`.
LLVM uses the best-covered copy of a function for the summary. Both old copies
of `submit` cover 17 of 18 regions: the integration copy misses the injected
metadata error and the unit copy misses coalescing a valid marker. The portable
coalescing regression exercises the missing unit-test path with actual marker
creation, duplicate acceptance and one consumption. The adapter now maps only the
success value into a boxed registration, forwarding the same native error
with no new fallback. The native WinRT round trip exercises the adapter and
the existing event-source fixture checks failed add and ticket retirement.
The new handoff regression uses an ordinary settings file beside a directory
at its lock path. It asserts rejection, preservation of both files, and no
reveal marker. A separate directory at the settings path makes the earlier
resolution failure deterministic across operating systems. The lock case also puts the acquisition-error path in the library binary.

Task 2.2 and archive remain open until the follow-up revision passes the
actual hosted strict gates and extracted Windows package verification.

## Follow-up hosted handle

The reviewed coverage fix is `ca2dc3d6bcc24e038441e738198154faa6f487aa`.
Its [hosted run 45842448247](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/45842448247)
is in progress, with Windows job `139987372792` and macOS job
`139987372455`. The first follow-up run, `45842073597` at `fd0b60b`, lacks
the portable duplicate-marker test. Use the exact revised run to verify the
test, coverage and package. The default branch was left at `fef92f1`.

The first follow-up `fd0b60b` finished with 9,643/9,643 lines,
1,025/1,025 functions and 14,612/14,613 regions. The downloaded coverage
JSON locates the sole remaining region in desktop instance activation. This
matches the duplicate-marker fix added in `ca2dc3d`. On the corrected run,
both hosted coverage steps passed and the Windows package verifier contract
step completed successfully. The Windows static-CRT release build and
extracted-package gates are still pending.

## Hosted acceptance complete

[Run 45842448247](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/45842448247)
completed successfully at `ca2dc3d6bcc24e038441e738198154faa6f487aa`.
Windows job `139987372792` passed the WinRT registration and removal
tests and the duplicate-marker regression in both the ordinary and
instrumented suites. Native credential round trips and foreground,
background and duplicate-instance desktop smokes passed. The downloaded
Windows report confirms 9,643/9,643 lines, 1,025/1,025 functions and
14,613/14,613 regions across 69 production files.

The Windows release binary was built with static CRT. The packaged ZIP
passed manifest and executable validation, byte comparison, and a native
smoke run on the extracted executable from outside its package directory.
The downloaded ZIP is 9,604,370 bytes with SHA-256
`44899941cba0e340c8ff9572a2e8299d7eeb6e408a0ba652072f379977ec6c1b`.
The recomputed executable SHA-256 matches the manifest. Both extracted
viewport captures were inspected and retained.

- [Extracted Windows app in light theme](../screenshots/hosted-ca2dc3d/windows-package-light.png)
- [Extracted Windows app in dark theme](../screenshots/hosted-ca2dc3d/windows-package-dark.png)

macOS job `139987372455` passed ordinary and instrumented tests, native
credential and desktop smokes, and development bundling. This technical
change has no requirement delta. Positive OS toast activation, login-session
behavior and approved publisher packages have separate acceptance gates.
