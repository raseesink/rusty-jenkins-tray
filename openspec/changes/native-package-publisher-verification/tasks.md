## 1. Publisher policy and ownership

- [ ] 1.1 Write failing policy/ownership tests, then implement independent team/certificate pins, host-target guards, retained signed freshness and consuming verified-owner transition; verify malformed/missing policy, wrong publisher/platform, final expiry/cancellation and cleanup without publication or launch.
- [ ] 1.2 Write failing child-runner tests, then implement bounded output, shared monotonic deadline, cancellation and kill/reap/unwind cleanup; verify with real child fixtures and deterministic operation failures that no live child or private app tree escapes errors.

## 2. Native verification adapters

- [ ] 2.1 Verify local macOS tool flags, write failing exact-operation tests, then implement fixed-path codesign Developer ID/team/app requirement and native execution assessment; verify rejection of actual generated ad-hoc packages and tampered bytes, and fixed error redaction.
- [ ] 2.2 Write failing Windows operation/result tests, then implement the fixed system Windows PowerShell Authenticode adapter; verify Windows PowerShell 5.1 compatibility, literal path transport, embedded-signature/status/certificate digest requirements, strict bounded output and actual unsigned-package rejection on Windows.
- [ ] 2.3 Exercise actual publisher-signed macOS and Windows packages with independent public pins, including wrong-pin and post-signing tampering controls; record native positive evidence and missing provisioning explicitly. Keep this task open when signing fixtures or platform access are unavailable; synthetic positive verdicts do not complete it.

## 3. Quality and lifecycle review

- [ ] 3.1 Document API, native OS networking, point-in-time limits and unconfigured release trust; pass formatting, strict Clippy, complete/native suites and unchanged 100% production line/function/region coverage on both platforms.
- [ ] 3.2 Review policy provenance, native identity matching, script/path argument separation, child teardown, freshness and owner lifetime; fix findings with regressions and commit review, then sync/archive and commit only after required gates pass.
