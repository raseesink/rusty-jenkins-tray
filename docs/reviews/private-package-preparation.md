# Private package preparation review

Review checkpoint: 2026-11-07, Windows checkout, implementation `5a55ec8`.

The extractor consumes the existing authenticated private snapshot through the
same entry validation stream as inspection. Portable path admission precedes sink
creation; tracked directories and create-new files prevent ordinary replacement.
AppleDouble entries are validated but omitted. Files use bounded writes, normalized
Unix modes and synchronization. The owner is returned only after archive identity
and final control validation. No native publisher approval or installation occurs.

Reader declaration and explicit drop close the snapshot before extractor cleanup;
the active output field precedes temporary directory ownership for unwinding.
Existing fault tests exercise each storage-operation failure and unwind, expiry,
cancellation, late identity rejection and source preservation. These conclusions
are source review, not fresh runtime proof.

The existing macOS native smoke already compares the prepared bundle bytes,
verifies its development signature and launches it. This review adds an explicit
post-launch owner-drop cleanup assertion and a repeated source-preservation check.
The added assertions have not been executed on this Windows host.

## Validation and remaining gates

- `scripts/test-windows-package-verifier.ps1` passed on this Windows host. This
  uses a simulated child process; it does not prove real executable startup.
- `rustc`, `cargo` and `rustup` are unavailable on PATH; the usual user Cargo bin
  directory is absent. Rust formatting, Clippy, tests and measured coverage could
  not run. No 100% coverage result is claimed for this checkpoint.
- macOS codesign/ditto/native smoke requires a macOS host and remains pending.
- This checkout has an origin remote. Older roadmap statements that no remote or
  Windows host exists describe prior environments and should not guide execution.

Keep tasks 2.1 and 2.2 open and do not archive this change until the required
Rust and native gates pass. Next establish the pinned Rust/MSVC build environment
on Windows and run the quality/native/package gates, then run the prepared-bundle
smoke and complete coverage on macOS. Publisher verification and explicit
installation remain subsequent feature work.

## Windows toolchain follow-up

Later on 2026-11-07, installed official Rust 1.99.1 with rustfmt, Clippy and
llvm-tools-preview under the ignored workspace `.toolchain` directory. The
installation used `--no-modify-path`; it did not change the user's PATH. Locked
Windows dependencies were downloaded into the workspace Cargo cache.

`cargo fmt --all -- --check` now passes. `cargo test --test package_preparation
--locked` reaches compilation but fails with `linker link.exe not found` before
project tests can execute. Visual Studio Community 2026 exists, but `vswhere`
finds no installation containing `Microsoft.VisualStudio.Component.VC.Tools.x86.x64`,
and the standard Windows SDK library directory is absent. Adding C++ desktop
tools/SDK to the existing system installation is pending user approval. This
supersedes the earlier missing-Rust observation, without establishing tests or
coverage as passing.

## Windows execution after C++ tools installation

The C++ tools and Windows SDK are now installed. The first real preparation run
failed four tests with `Executable`: ZIP fixtures inherited Windows DOS creator
metadata, so their Unix executable modes were not interpreted as intended.
Explicit `System::Unix` metadata in the shared synthetic ZIP producer fixes the
fixture across hosts without relaxing production validation. All 13 inspection
and 5 preparation tests now pass on Windows, including failure/unwind cleanup.

Formatting and strict all-target/all-feature Clippy pass. A narrowly scoped Clippy
allowance documents Windows-only read-only attribute restoration in the migration
test; Unix permissions are not changed by that block. cargo-llvm-cov 0.9.1 is now
installed in workspace storage.

The sandboxed full suite stopped at two registry fixtures. Re-running the library
suite with native registry access passes all 60 tests, confirming those setup
failures were sandbox-dependent. Full integration, native smoke and coverage
results remain pending; macOS producer smoke still needs a macOS host. These
results supersede the earlier missing-linker checkpoint.

The complete suite subsequently passed all 113 desktop-shell tests (two native
smokes ignored), then stopped at two instance-lifecycle regressions. Windows
normalizes a trailing `..` before the prior filename check; the resulting existing
directory was accepted as configuration. Resolution now requires an existing
resolved target to be a regular file. File symlinks retain canonical identity;
directories and other nonregular targets fail before ownership admission.

The marker-preservation assertion also read a file while its Windows byte-range
lock was held. It now checks the retained bytes after releasing ownership. This
keeps the production lock unchanged. The existing regressions failed before these
changes and all 11 instance-lifecycle tests pass afterward. Formatting and strict
all-target/all-feature Clippy pass again. The full suite must continue beyond the
previous stopping point; no complete-suite or coverage success is claimed yet.

## Native Windows smoke checkpoint

All three explicitly ignored `credentials_native` smoke tests pass outside the
sandbox, exercising disposable vault entries through replacement, restart,
per-project isolation and deletion. Both ignored `desktop_shell` native Windows
smokes pass (foreground and initially hidden/background tray reopen). Generated
light/dark screenshots were inspected and retained as
`docs/screenshots/windows-native-light.png` and `windows-native-dark.png`. These
are application frame captures, not proof of physical tray input, login-session
launch, visible notification delivery or release-package behavior.

The full no-fail-fast run exposed an old desktop test using a directory to exercise
configuration parsing. It now uses malformed file bytes and passes its focused
rerun, preserving configuration-error coverage after directory admission tightened.
Two further targets currently fail: login file storage treats a non-directory
parent as absent on Windows, and repeated configuration replacement fails under
concurrent reading. Diagnose and fix these before claiming the full gate. A full
instrumented Windows run has started; coverage remains unproven.

## Storage failure diagnosis and correction

The ordinary no-fail-fast suite has finished: its failing targets were the old
desktop configuration fixture, login file storage and concurrent configuration
replacement. The desktop fixture correction passed separately as recorded above.

Windows maps a path beneath a regular-file parent to `NotFound`, unlike Unix's
`NotADirectory`. FileStore now checks the first existing ancestor before reporting
absence: it must be a directory. Missing nested directories still report absent;
existing file ancestors and other storage errors remain failures. Added nested
missing/file-parent regressions and the original failing case now pass in all 12
login-launch tests. Formatting and strict Clippy pass again. This changes neither
registry registration nor automatic launch policy.

A standalone ignored-workspace probe reproduced the configuration failure using
the pinned atomicwrites dependency directly: an atomic replacement concurrent
with `fs::read` failed at iteration 6 with Windows error 5 (`AccessDenied`). Thus
the failed repeated-replacement test is not merely a JSON decoding assertion.
The write path needs further investigation and regression validation before this
Windows quality gate can pass. Do not weaken the concurrent-reader guarantee or
claim full coverage based on the focused storage fix. The live instrumented run
began before that fix and therefore cannot establish its coverage.

## Concurrent Windows replacement correction

ConfigStore now retries Windows atomicwrites internal errors 5/32/33 at most
32 attempts, waiting 2 ms between attempts (31 waits maximum). Permanent ACL or
read-only failures still return Storage after the bound; callback write failures
and other errors return immediately. The same serialized candidate is used on
each attempt, without repeating the user edit closure. Every attempt uses the
existing synchronized atomic writer; there is no truncate/delete fallback and
memory is published only after success. Non-Windows writes remain single-attempt.

Review confirmed that retry admission is limited to native filesystem errors,
that attempts are bounded, and that retry failure preserves the existing fixed
error category. All 15 project-configuration tests pass, including the original
real concurrent-reader regression. A deterministic Windows unit test verifies
eventual success for each contention code, exact exhaustion and wait counts,
and immediate rejection of callback errors and non-contention errors. Formatting
and strict all-target/all-feature Clippy pass. Full-suite and instrumented results
from builds preceding this fix do not establish its final coverage; rerun the
affected targets and full gates before closing the change.

The clean current-code instrumented run passes all 61 library tests. Both
instrumented native Windows tray/window smoke tests and all three disposable
credential smoke tests also pass. The ignored native-alerts integration target
contains zero Windows tests, so its successful invocation does not add positive
notification evidence. The full instrumented integration run is still live, and
the actual static-CRT Windows release build has started for extracted-package
verification. No coverage threshold or release-package success is claimed yet.

## Completed Windows run and release-package evidence

The clean all-target/all-feature instrumented Windows suite now completes with
exit 0, including both previously failing storage targets. Instrumented native
tray and credential smokes also pass. The measured gate fails honestly at
99.84% lines (14 missed), 99.89% functions (1 missed) and 99.71% regions (39 missed).
Package inspection and preparation each have 100% lines/functions/regions.
No source exclusions were added. Remaining uncovered lines span native alert and
registry error handling, bundle validation, startup diagnostics, login file-store
ancestor checks, artifact staging and Windows packaging. Region/function gaps must
also be resolved before closing the gate, not just the uncovered-line list.

The actual x86_64 Windows release executable built successfully with
`-C target-feature=+crt-static`. The shipping package command created
`target/package/RustyJenkinsTray-windows-x64-dev.zip`.
`scripts/verify-windows-package.ps1` completed with exit 0: exact archive inventory,
manifest/version/architecture, SHA-256 and byte equality passed; the extracted
executable launched from outside the checkout and produced both light/dark native
smoke captures in `target/windows-release-package-smoke`. This is a local unsigned
development ZIP, not an installer, public signed release, or remote CI result.

Next close the explicit Windows coverage gaps with regressions, then obtain the
required macOS prepared-bundle smoke before sync/archive. This checkpoint
supersedes earlier statements that the Windows suite and package smoke were live.

## Error-path coverage follow-up

Added invalid-path regressions for bundle destination probing, unavailable native
macOS metadata tooling on Windows, Windows ZIP publication, startup journal
metadata and authenticated artifact publication. Each asserts failure rather than
publication or false readiness. Added relative missing-entry, empty-path and NUL
path tests for login storage. All new focused instrumented tests and strict Clippy
pass; production source is unchanged by this follow-up.

Accumulated current-source coverage now measures 100% functions, 99.91% lines and
99.78% regions. The remaining fully uncovered line list is native alert registry
open errors, native login registry errors and login ancestor metadata errors.
Partially covered regions also remain; removing every fully uncovered line alone
will not establish the region gate. No source exemptions or threshold changes
were introduced. Continue closing these paths before archive.

Windows sharing-denial tests now hold actual executable inputs with sharing
disabled, proving bundle/ZIP preflight rejects unreadable inputs without publishing
an archive. A native login context test rejects a relative executable before
registration access. These focused instrumented tests and strict Clippy pass.
Coverage is now 100% functions, 99.91% lines and 99.79% regions (28 regions missed).
Windows packaging itself now measures 100% in all three dimensions. Remaining
regions include native WinRT/registry failures and filesystem metadata failures;
the next tests must exercise those boundaries, rather than count an unrelated
generic error conversion as equivalent evidence.

## Final macOS preparation gate

On 2026-11-07, the current macOS arm64 checkout completed the full instrumented
all-target/all-feature suite and all three ignored desktop native smokes. The
actual generated app was signed, archived with ditto, prepared through the library,
compared byte-for-byte, verified with codesign and launched from an unrelated
directory. Light/dark captures differ, the original bundle stays unchanged, and
dropping the prepared owner removes its app tree after the child exits. The
separate signed-bundle notification permission-query smoke also passes; this
does not prove visible notification delivery.

The initial sandboxed run could not bind a loopback listener. The complete run
outside that restriction passes. Its strict report exposed one login-store region
missing in the unit-test instantiation even though integration tests covered the
same source coordinate. A Unix unreadable-file regression now verifies Storage,
restored permissions and retained bytes in that instantiation, complementing the
existing Windows sharing-denial test. No production code, exclusions or thresholds
changed. The complete run plus the supplemental five passing storage unit tests
passes the original strict report: 8,901/8,901 lines, 936/936 functions and
13,578/13,578 regions. Formatting and strict all-target/all-feature Clippy pass.
Branch coverage is not measured. Logs are under ignored
`target/macos-preparation-{coverage,final-coverage}.log`.

Final source review reconfirmed validated path admission before sink creation,
create-new file semantics, tracked explicit/implicit parents, bounded writes,
AppleDouble omission and ordinary 0644/0755 modes. The snapshot reader drops before
the extractor, and the active output handle precedes temporary-directory ownership
in field drop order. Every ordinary storage failure and late validation failure
returns no owner; existing unwind regressions preserve cleanup. Inspection-only
calls still use a no-output sink. No additional production defect was found.

The completed Windows full/native/package and strict coverage evidence is recorded
in `windows-credential-coordination.md`; it supersedes the earlier Windows gate
checkpoints above. Together these close this change's platform preparation gates.
All four explicit macOS disposable native Keychain tests also pass, including the
concurrent read/mutation/deletion regression (52.48 seconds for the suite).
They do not establish public publisher trust, installation, actual login-session
launch, visible/clickable notifications or remote CI execution. Native publisher
verification and explicit installation remain the next delivery steps.
