## 1. Deterministic operation boundaries

- [ ] 1.1 Write failing alert operation-trace tests, then extract private Windows registry/WinRT operations; verify request/check/send successes and every primitive failure short-circuit with fixed errors, no implicit registration and no retry.
- [x] 1.2 Write failing login registry operation tests, then extract its private boundary; verify absent key/value, decode failures, open/read/create/write/delete failures, exact value isolation and no calls after failure; retain disposable real registry round trips.
- [x] 1.3 Write failing ancestor metadata fault tests, then add a private metadata callback to the shipping FileStore walk; verify genuine absence, directory admission, file ancestor rejection and I/O-error propagation without changing source paths.

## 2. Review and validation

- [ ] 2.1 Verify formatting, strict all-target/all-feature Clippy, complete instrumented Windows suite, native desktop/vault smokes and coverage reports; keep real adapters measured, close remaining failure gaps and enforce 100% lines/functions/regions without exclusions.
- [ ] 2.2 Review native call/argument parity, fault placement, operation ordering, redaction and lack of side effects; fix findings with regressions, commit review, archive this technical change (no spec deltas), and reassess the separate macOS/package-preparation gate honestly.
