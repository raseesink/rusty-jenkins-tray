# Native Windows failure boundaries

## Registry checkpoint

Implementation: `55e9db0`. Tests were written first and failed to compile against
the missing operation boundary; the private trait and shipping delegation then
made them pass. No public API or dependency changed.

Source review confirms the native wrapper still uses HKCU, opens existing keys
with the prior default read flags, creates keys with the prior defaults, and
reads/sets/deletes only the captured value. Native registry calls return their
original I/O results to the same read/write policy. Missing key/value remains
absence, other errors remain Storage, and decoding remains bounded and strict.
The create-subkey disposition is discarded as before. Backend serialization,
comparison and readback remain outside this extraction and unchanged.

Recording-operation tests assert exact key/value arguments, successful traces,
missing versus permission/I/O read errors, invalid stored types and failures at
create/set/delete. Each failure asserts the complete trace prefix, so later calls
and retries cannot silently occur. They invoke shipping read_with/write_with,
rather than testing an unrelated generic error conversion.

Both the new fault test and existing isolated real-registry round trip pass under
coverage instrumentation outside the sandbox. Formatting and strict all-target,
all-feature Clippy pass. Review found no additional registry findings at this
checkpoint. The complete change, native alert/metadata boundaries, full current
coverage gate and archive remain pending; no new whole-project coverage result
is claimed from these focused runs.

## Ancestor metadata checkpoint

Implementation: `61351bc`. The fault test first failed because the private
metadata boundary was absent. FileStore now delegates reads to the same private
read routine with a native metadata callback. Only ancestor lookup is injectable;
initial symlink metadata, regular-file/size validation, file opening and bounded
UTF-8 reading retain their native implementations and ordering.

Review confirms the ancestor iterator, empty-relative-parent substitution with
`.` and missing/file/error classifications are unchanged. The callback remains
private, has no configuration/global selector, and receives the original path
references. Tests assert exact lookup order and stop points for permission and
other I/O errors at each ancestor, absent-parent continuation, directory admission,
file rejection and preservation of fixture bytes. Existing files must not consult
the ancestor callback at all. No additional findings arose in this extraction.

All three FileStore unit tests pass with coverage instrumentation; all 12
login-launch integration tests pass. Formatting and strict all-target/all-feature
Clippy pass. Native alert operations and the final clean full/native coverage
gate remain pending; accumulated earlier source coverage is not a fresh gate for
these changed internals.

## Alert operations checkpoint

Implementation: `88b7239`. The operation-trace tests failed first against the
missing private trait. Native operations now forward each existing registry and
WinRT primitive; permission/send orchestration uses those same boundaries with
either native handles or recording fixtures. Public NativeAlerts APIs and default
application identity remain unchanged.

Review compared the native call sequence and arguments: HKCU AppUserModelId key,
DisplayName and ShowInSettings values, notifier identity, permission Setting,
XmlDocument creation/load, toast construction and Show are preserved. Check does
not create registration, send does not register, and neither flow retries. Every
primitive failure is injected through shipping orchestration and checked against
the exact trace prefix and fixed Native result. Missing identity produces
NotDetermined only for inspection; registration failure remains Native. XML input
is asserted against the existing payload generator. Handle types remain associated
private types, with no invalid native handles or global fault selector.

Both the deterministic trace test and real disposable registration/send fixture
pass under instrumentation outside the sandbox. Strict Clippy passes. Native OS
request acceptance does not prove visible notification delivery. No additional
findings arose in this checkpoint. All three boundary implementation tasks are
complete; clean full/native coverage and final review/archive remain open.

## Native credential deletion issue discovered during final validation

Both current-code instrumented desktop smokes pass. The parallel native credential
smoke failed after successful deletion: a fresh read still returned the generated
build-options entry (`credentials_native.rs`, final absence assertion). An isolated
run of that unchanged test passed. Five additional unchanged parallel native
suite runs failed three times, including the worker-managed credential final
absence assertion once. Three serial-suite runs passed without changing the code
or assertions. Logs are retained under ignored `target/windows-credential-probe-*`
and `target/windows-credential-serial-*` files.

The pinned windows-native-keyring-store documentation warns about ordering and
busy-thread behavior; its implementation forwards get/delete directly to native
credential calls. This is supporting context, not a proven diagnosis of these
failures. The vault serializes cooperating mutations but reads are not under that
guard. It remains unproven whether read coordination, persistence semantics or
another native effect explains the observed readback. No secret values were
printed. All tests use unique generated fixture identities and cleanup guards.

Do not turn the native gate green by changing only test scheduling or retrying the
assertion. Investigate deletion/readback and production coordination with a
regression before claiming reliable native deletion. This issue is distinct from
the alert/registry operation extraction; the complete change stays open while
final validation continues.

The full instrumented suite has now terminated with one failing target:
project_discovery_worker observed a request admitted immediately after the result
channel closed on a worker panic (`Ok(2)` versus expected `Err(Closed)`). This
exposes a shutdown/publication ordering race to fix, not a reason to weaken the
assertion. Coverage measures 100% functions, 99.98% lines and 99.90% regions, but
the failed suite/native credential gate prevents declaring validation complete.

Finalization: the credential coordination and discovery ordering fixes are
reviewed and committed. The current full Windows suite, native desktop/vault
smokes, release ZIP verifier and strict 100% line/function/region gate pass; see
docs/reviews/windows-credential-coordination.md for final evidence. This technical
change is archived at
`openspec/changes/archive/2026-11-07-native-windows-failure-boundaries`; it has no
spec delta. Private package preparation remains open because its required macOS
prepared-bundle smoke has not run here. The user requested stopping after this
cycle; no next feature is started.

## Discovery teardown ordering fix

Added a deterministic regression that records admission state when the discovery
source is destroyed, on both failed publication and panic unwinding. It failed
before the fix, without requiring a lucky thread schedule. A local drop guard now
sets the shared stop flag before function arguments (including the result sender)
are destroyed. Consequently result-channel closure cannot advertise a stopped
worker while new requests still see open admission.

Review confirms the guard does no allocation, waiting, error logging or replay;
it only release-stores the same flag used by request admission and cancellation.
It does not catch/suppress the panic: join still returns Panicked. Existing queued
request coalescing and revision checks are unchanged. The deterministic regression
and both threaded discovery integration tests pass, also under instrumentation.
Formatting and strict Clippy pass. Credential deletion investigation and the clean
full coverage gate remain open; this focused proof does not clear either.
