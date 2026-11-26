# Native package publisher verification

Implementation checkpoint: `ad866e3`, 2026-11-07, macOS arm64.

Public policy/ownership tests first failed for missing publisher APIs. Private
orchestration and child tests first failed against missing runner operations.
The implementation now consumes a prepared owner and preserves its signed
publication/expiry bounds. Only the native public path can produce an approved
owner; deterministic positive adapters and ownership-only fixtures are private
test code. Missing policy, host/target mismatch, wrong publisher and control
failures return no owner. Neither package input nor the downloaded manifest can
construct a policy or replace native adapters.

The pinned subprocess library supplies bounded concurrent communication without
reader-thread joins. Capture writers reject output beyond 4096 bytes per stream.
A kill/wait guard owns each spawned job before communication setup; communication
handles precede it in field order. Real child tests assert cached exit/reap state
after success, failed exit, stdout/stderr overflow, timeout, cancellation and
clock-callback unwind. Deterministic orchestration tests cover read/status/spawn
errors. Pending final coverage must establish remaining native adapter boundaries.

Local codesign/spctl manuals confirm strict/deep/all-architecture verification,
literal requirements and execution-assessment/cache flags. The requirement is
also compiled by real csreq during the argument regression. It requires Apple
Developer ID issuer/leaf OIDs, fixed application identifier and the validated
team, rather than parsing display text or accepting signature integrity alone.
Actual generated development-bundle rejection is integrated into native smoke;
no public signed/notarized fixture is available yet.

## Review fixes

The initial Windows transport used a plain `-Command` script argument. The new
exact-transport regression failed against that implementation; the adapter now
uses UTF-16LE Base64 `-EncodedCommand`. The regression decodes the exact argument
back to the fixed script. This avoids dependence on command-line quote handling
for JSON/string literals. Literal app paths travel only through a dedicated
environment variable, never interpolated into script text. No profile, interactive
prompt, execution-policy override or arbitrary downloaded script is enabled.
Windows process creation now suppresses console windows.

The module-qualified security cmdlet is scoped to the system built-in module
directory. The script requires Valid embedded Authenticode and hashes the returned
signer's DER certificate with SHA-256. Rust strictly parses the tiny result and
matches the independent byte pin. Native denial and malformed/backend output
cannot become success. SystemRoot is trusted host context, not an immutable
defense against a process already controlled by the same user.

## Final macOS checkpoint

The communication-setup boundary now has a regression that first failed against
the missing private attach routine. Its injected setup failure reaps the already
started real child. Shipping setup still calls the same Job::communicate under
the same guard; only the private operation boundary changed. Additional tests
verify pre-admission cancellation, expiry at final process success and EOF before
process exit. The native public entry now explicitly rejects unsupported hosts
instead of treating every non-macOS host as Windows. Both macOS architectures,
foreign policies/hosts, missing policy, time boundaries and owner cleanup are
tested through shared orchestration; real public preparation tests remain separate
from the synthetic ownership-only fixtures.

The final clean macOS full instrumented suite and all three desktop native smokes
pass, including actual development-bundle rejection and rejection/cleanup after
modifying the prepared Info.plist. The original signed app stays unchanged. The
signed-bundle alert permission query also passes; it does not establish positive
notification presentation. Strict coverage passes with 9,208/9,208 lines,
964/964 functions and 13,980/13,980 regions, without production-source exclusions
or threshold changes. Branch coverage is not measured. Log:
`target/publisher-complete-macos-coverage.log`. Formatting, strict all-target/
all-feature Clippy and strict OpenSpec change validation pass.

Exact publisher/runner source copies pass strict Windows GNU Clippy against real
subprocess/base64/serde dependencies in the ignored isolated checker; surrounding
prepared-owner/domain declarations are stubs. This is module compilation, not a
full Windows application build or native runtime proof. The script also parses
under local macOS PowerShell; this does not establish Windows PowerShell 5.1
compatibility or Authenticode execution. Generated result documents exercise
shipping strict protocol parsing and the encoded-command regression decodes the
exact fixed script.

Actual Windows PowerShell 5.1 execution, unsigned-package rejection and full/native
coverage of this changed source remain open. Positive pinned publisher fixtures
on both platforms, release provisioning and installation remain open. No public
release identity has been invented, and no user trust store was changed. Tasks
2.2, 2.3, 3.1 and 3.2 remain incomplete; do not sync/archive this change yet.

## Positive fixture harness

The explicit ignored integration test now accepts a matching-version signed ZIP
and independent public pin, then requires native success, wrong-pin rejection,
private tampering rejection and cleanup. Re-preparation against the original
signed archive hash checks source preservation. It uses the established public
synthetic metadata key/time, isolating OS publisher policy from feed provisioning.
It imports no certificate, changes no trust store and never launches the candidate.
The default target passes three tests and reports this fourth test ignored;
strict all-target/all-feature Clippy passes. No suitable signed fixture was
supplied, so the positive test has not executed and task 2.3 stays open. Shipping
production source is unchanged after the full 100% macOS gate above.

## Complete Windows source-check follow-up

The full real project now passes locked all-target/all-feature Windows GNU cargo
check and strict Clippy using a verified workspace-local llvm-mingw compiler.
This includes the actual Authenticode adapter and its test source rather than
only the earlier isolated scratch module. Source revision:
`e93e8694c55a43d4e3499431b658b4e03a56dd99`; see
`docs/reviews/windows-cross-compiler-check.md`. This is type checking on macOS,
not Windows PowerShell execution, unsigned/signed native verification or native
coverage. All pending publisher tasks and fixture requirements remain open.

## Native Windows Authenticode compatibility probe

Hosted Windows job `130384385147` at `6147c54` passed the existing
`generated_structural_fixture_never_counts_as_publisher_approval` test in
both ordinary and instrumented runs. The child runner maps any nonzero exit
to Untrusted, so that test alone cannot distinguish the expected unsigned
verdict from a script or command error.

The new Windows-only test copies the real unsigned Rust test executable into
a disposable directory with spaces, Unicode and shell punctuation in its name.
It runs a diagnostic script with the same executable path, no-profile flags,
module search path and literal file environment variable as the shipping
command. It parses the exact shipping script in the actual Windows PowerShell
5.1 Desktop parser and requires a `NotSigned` verdict before checking
rejection through the unchanged shipping command. The
updated test compiles under the Windows cross-check and strict Clippy. Its
diagnostic script parses in local PowerShell. Task 2.2 stays open until the
test runs on Windows. The positive publisher fixture gate remains separate.

The [hosted probe run 45843984836](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/45843984836)
is running at `dcd7c1bdf66f7a4b8004a51603ccb61cc87a4f22`, Windows job
`139992722090`. The native verdict requires that job's test output.

The unfiltered ordinary Windows suite at `dcd7c1b` completed successfully
on job `139992722090`. The Windows-only probe is included as an ordinary
unit test, without an ignore flag. It requires the native parser and literal
path query to return `5.1 Desktop NotSigned` for a real unsigned Rust
executable, followed by rejection from the shipping adapter. The same suite
runs the generated unsigned-package rejection and protocol controls. This
completes the Windows adapter compatibility task. The job is still running
the instrumented suite. Retrieve the named test log on completion.

Approved, independently pinned publisher fixtures are still needed on both
platforms for the positive, wrong-pin and tampered-package cases.
