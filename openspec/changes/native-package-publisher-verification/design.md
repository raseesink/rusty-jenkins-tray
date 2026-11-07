## Context

See proposal.md. `PreparedPackage` owns a private snapshot and extracted tree, with a structural summary; it intentionally carries no publisher approval. The release validator retains signed freshness bounds. Both platforms have measured full/native gates, but actual public signing identities and a publisher endpoint are not provisioned. Cargo forbids unsafe code throughout this crate.

## Goals / Non-Goals

**Goals:** Add a consuming trust transition over the same private owner; test native policy and subprocess lifetime without enabling installation. Keep trusted host adapters distinct from downloaded input.

**Non-Goals:** Trust-store changes, certificate enrollment, installer implementation, persistent approval caching, public-release provisioning or treating ad-hoc signatures as a production mode.

## Decisions

- Add validated policy constructors for a ten-character uppercase alphanumeric Apple team and an exact 32-byte Windows certificate digest. There is no default trusted publisher. Policy comes from a trusted caller/build configuration, never package data. Do not use certificate display names or SHA-1 thumbprints as identity pins.
- Consume `PreparedPackage` into a non-Clone publisher-verified owner retaining the same TempDir. Retain signed validity information privately during preparation so callers cannot extend release freshness by supplying a new expiry. Reject host/target mismatch before native work. Public native verification always selects native adapters; deterministic injected orchestration remains private to tests.
- On macOS use absolute `/usr/bin/codesign` verification with strict/deep/all-architecture checks and a generated requirement for Apple Developer ID, the fixed app identifier and validated team. Require `/usr/sbin/spctl` execution assessment as a separate check. Never infer trust by parsing localized codesign display text or exit status from signature integrity alone. Check installed tool flags against local manuals before implementation; no ad-hoc fallback.
- On Windows use the system Windows PowerShell executable with a fixed, embedded, noninteractive/no-profile script and the module-qualified Authenticode cmdlet. The tool location is trusted host configuration resolved from the Windows system directory, not PATH, package metadata or an executable bundled with an update. Pass the literal executable path as data, without interpolation into script source. Require Valid status, embedded Authenticode signature type, and SHA-256 of the returned signer's DER certificate. Emit only a tiny strict versioned machine result; reject malformed/additional output. This preserves unsafe-code prohibition without raw WinVerifyTrust FFI. Verify Windows PowerShell 5.1 compatibility on the actual host; never skip checks or silently use an optional PowerShell installation.
- Add a private child runner with null input, concurrently bounded/drained stdout/stderr, monotonic deadline and cooperative cancellation, kill/wait on every incomplete path and unwind cleanup. Use pinned subprocess 1.2.3 for safe cross-platform bounded-time communication, with an application-owned kill/wait drop guard and bounded capture writers. This avoids blocking reader-thread joins when another process retains an inherited pipe. Apply one total verification budget across checks. OS trust/revocation may use networking; do not promise offline trust assessment or interruptibility of arbitrary kernel syscalls.
- Test shipping orchestration and exact arguments through recording operations, plus real child success/failure/overflow/timeout/cancellation/reaping. Real generated development packages must be rejected on each host. Positive publisher evidence needs actual signed/notarized app and Windows signed executable matching independently supplied public pins; fixture verdicts remain labeled synthetic.

## Risks / Trade-offs

- OS trust policy/revocation and tool output vary → bounded native calls, strict machine output on Windows, designated requirement on macOS and actual host regressions.
- PowerShell startup cost/policy restrictions → background-only blocking API and explicit Unavailable failure; no weakening of system policy or fallback approval.
- Same-user tree mutation after approval → point-in-time evidence only; later installation must retain/recheck ownership and prevent source substitution. No persist/install method here.
- Public identities/positive native fixtures unavailable → keep release trust unconfigured and the positive evidence gate open. Do not substitute synthetic positive tests for publisher delivery.
- Certificate renewal → exact Windows certificate pin requires deliberate out-of-band policy update; key lifecycle remains a rollout prerequisite.

## Migration Plan

No settings migration or desktop action. Implement TDD and run unchanged full/native coverage gates. Require platform rejection evidence and positive signing-fixture evidence separately. Sync/archive after required tasks and review gates pass; installation remains a subsequent cycle.

## Sources

- Apple TN2206: https://developer.apple.com/library/archive/technotes/tn2206/_index.html
- Microsoft Get-AuthenticodeSignature: https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.security/get-authenticodesignature
- Microsoft PE signature verification: https://learn.microsoft.com/en-us/windows/win32/seccrypto/example-c-program--verifying-the-signature-of-a-pe-file
