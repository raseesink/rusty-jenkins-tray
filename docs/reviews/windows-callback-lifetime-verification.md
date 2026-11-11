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
