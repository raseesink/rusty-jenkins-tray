# Windows credential coordination investigation

2026-11-07, pinned windows-native-keyring-store 1.1.0 and keyring-core 1.0.1,
Windows MSVC host. No production persistence policy changed during investigation.

## Observed application failure

The unchanged native credential suite failed 3/5 parallel runs on immediate
post-delete absence assertions, affecting both job options and worker-managed
controller credentials. The failed job-options test passed alone. Serial native
suite scheduling passed 3/3 runs. This is reproducible evidence of sensitivity,
not grounds for weakening the tests or declaring deletion reliable.

## Controlled provider experiment

An isolated executable in ignored `.toolchain/credential-probe.rs` uses the pinned
provider directly, without application serialization or JSON parsing. Each mode
starts three synchronized threads, each with 30 unique fixture entries. It uses
the dedicated `RustyJenkinsTray.native-probe` service and PID/time/mode/thread/index
account names, prints counts only and attempts fixture deletion after each loop.
Each lifecycle writes, reads, replaces, reads, deletes, then immediately reads.
All normal-operation errors are counted separately from successful stale reads.
Provider modifiers select Enterprise or Local persistence explicitly. No real
controller identities or secret contents are inspected or printed.

The refined probe also guards cleanup deletes, avoiding uncoordinated cleanup as
a confounder. Observed results, each out of 90 lifecycles:

| Persistence | Coordination | Stale post-delete reads | Operation errors |
| --- | --- | ---: | ---: |
| Enterprise | Mutations only | 2 | 3 |
| Enterprise | Each read and mutation | 0 | 0 |
| Enterprise | Whole lifecycle | 0 | 0 |
| Local | Mutations only | 3 | 1 |
| Local | Each read and mutation | 0 | 0 |
| Local | Whole lifecycle | 0 | 0 |

An earlier probe likewise observed stale reads under both persistence settings
with mutations-only coordination. These finite experiments support individual
operation coordination as the next candidate, not an absolute reliability claim.
Switching Enterprise to Local alone is contradicted as a sufficient fix.

## Next implementation and proof

The vault currently serializes saves/deletes with a process mutex and a native
cross-process mutation gate. Public load methods invoke get_secret outside that
coordination. Introduce consistent process coordination for reads while preserving
the existing native mutation gate, public error semantics, absence distinction,
identity, and persistence policy. Conditional write code already calls get_secret
inside its mutation guard, so it must not recursively acquire the new read guard.
Keep read-only calls from creating OS mutation artifacts solely for coordination.

First add a deterministic read-versus-mutation exclusion regression at the shared
coordination boundary and an ignored generated-entry native contention regression.
Then verify the unchanged parallel native suite and the new contention regression
repeatedly. Preserve unknown/error outcomes; do not substitute delayed assertions,
unbounded retry, test-only serialization or false absence. Review read recursion,
guard drop order, worker responsiveness and all public read entry points. Run the
full quality/coverage gate afterward. Cross-process and external credential-writer
behavior remains a separate limitation unless demonstrated by additional tests.

## Implementation checkpoint

Both public loads now hold the same private process guard as mutations. A
controlled provider asserts that every native get/set/delete executes while that
specific mutex is held. The focused test failed on the first uncoordinated load
before implementation and passes afterward. It also covers separate vault instances,
both credential kinds, conditional stored/kept behavior, successful reads after
deletion, and read-only access without creating the configured gate directory.

The new ignored native contention regression runs three threads through 20
generated controller/job-options pairs each, with fresh providers, immediate reads
and cleanup guards. Five parallel suite runs (including all existing native tests)
pass after the fix, compared with 3/5 failures previously. No sleeps, retries,
changed persistence modifiers or serialized test scheduling were introduced.
Focused controller/build-options tests, JSON/properties import and migration tests,
formatting and strict Clippy pass.

Source review confirms all three production get_secret sites are guarded: the two
public loads use the process guard; the conditional check retains its existing
mutation guard. Conditional paths do not call a newly guarded public load. The
native mutation gate is still acquired after the process guard and released before
process waiters wake. Load guards cover native access and decoding, not subsequent
Jenkins HTTP requests; error handling and zeroization are unchanged. No additional
findings arose in this checkpoint. Finite native success is evidence for the fix,
not proof about external writers or all OS conditions. Clean full coverage/native
validation and spec sync/archive remain pending.

## Clean Windows validation checkpoint

The clean all-target/all-feature instrumented Windows suite completes with exit 0
after the coordination and discovery teardown fixes. Current instrumented native
desktop foreground/background smoke and all four credential smoke/contention tests
also pass. The Windows native-alerts integration target has no ignored tests; no
visible notification-presentation claim follows from its invocation.

Added an explicit fixed-message regression for ordinary discovery read failures;
all three discovery-worker integration tests pass under instrumentation. Formatting
and strict Clippy pass. The overall threshold check still fails: 100% functions,
99.99% lines (one missed) and 99.91% regions (12 missed). Aggregated missing-region
locations are discovery request-channel closure, instance path/open metadata
failures, and FileStore file-open failure. No native adapter or source exclusion
was introduced. These remaining failure paths must be exercised before final
validation, spec synchronization and archive; passing vault-focused coverage alone
does not satisfy the project-wide requirement.

## Remaining failure-path validation

Added a closed command-receiver test proving discovery send failure returns Closed,
and a real Windows sharing-denial test proving FileStore file-open failure is
Storage rather than absence, with input bytes retained. Added a small private
ownership-path boundary to test each absolute/parent/metadata/canonical/open
failure deterministically. The tests first failed against the missing boundary,
then passed with it. They assert the complete operation prefix, fixed error,
unchanged settings bytes and no admitted lock artifact. Malformed adapter paths
also exercise the existing filename guards; no validation was deleted.

Review compared the native wrapper with the prior calls: absolute path conversion,
parent creation, symlink and following metadata, canonicalization and nontruncating
read/write/create open options are unchanged. Actual OS locking, explicit unlock,
reserved names and resolved-file admission are unchanged and outside the private
fault selector. It adds no public injection point, dependency or global switch.
All three focused instrumented tests, all 11 real instance lifecycle integration
tests, formatting and strict Clippy pass. No additional findings arose. Recollect
clean full/native coverage for this changed source before evaluating thresholds.

## Current clean run and reporting discrepancy

The latest clean full instrumented suite completes with exit 0. Instrumented
foreground/background desktop smoke and all four credential smoke/contention
tests pass. The current static-CRT release was rebuilt, packaged as
`target/package/RustyJenkinsTray-windows-x64-current.zip`, and passed the shipping
extraction/identity/hash/byte/native-smoke verifier with fresh captures under
`target/windows-current-release-smoke`. The ZIP remains unsigned development
output; it is not a signed installer or remote CI result.

The strict summary still exits 1 at 100% functions, 99.99% lines and 99.92%
regions (one line and 11 regions reported missed). JSON export is retained at
`target/windows-final-coverage.json`. Its file summaries identify bundle, config,
instance, discovery and login store, but their file segments have no zero-count
covered segments; aggregating exported function regions by normalized source
coordinate across binaries likewise finds no zero-count region. This discrepancy
requires investigating LLVM's per-binary/function-instantiation summarization.
It is not proof that the gate passes or permission to exclude those files. Do not
add speculative source branches or declare an LLVM defect without stronger evidence.
Keep final coverage tasks and archives open until a reproducible report satisfies
the unchanged thresholds or an actual remaining test gap is found and covered.

## Strict coverage gate passed

LLVM's grouped summary merges covered and total counts using maxima across
instantiations, rather than unioning source coordinates. See upstream
[summary grouping](https://github.com/llvm/llvm-project/blob/main/llvm/tools/llvm-cov/CoverageSummaryInfo.cpp)
and [coverage merge](https://github.com/llvm/llvm-project/blob/main/llvm/tools/llvm-cov/CoverageSummaryInfo.h).
Reconstructing each group's best-covered count reproduced all eleven missing
regions despite the merged text output having no zero-count coordinates.

Supplemental unit tests now cover complete success/error paths in individual
instantiations: bundle input/destination, file validation, discovery admission,
bounded retry outcomes and ownership resolution/admission. Production source,
source exclusions and reporter thresholds are unchanged.

The original strict report command now exits 0: 8,990/8,990 lines, 952/952 functions
and 13,729/13,729 regions. Profiles comprise the clean full instrumented run,
current native desktop/vault smokes and supplemental passing tests against
unchanged production source. Formatting and strict all-target/all-feature Clippy
pass. Current release ZIP verification remains applicable. This proves Windows
source coverage, not branch coverage, macOS execution or coordination with external
credential writers. Spec sync/archive is the next step.
The controller-credentials requirement has now been synced verbatim and all 39
main specs validate. The completed coordination change is archived at
`openspec/changes/archive/2026-11-07-coordinate-vault-reads`.
