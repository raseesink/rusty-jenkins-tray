## 1. Durable configuration

- [x] 1.1 Write failing configuration regressions for restart/defaults, malformed values, independent controllers, relocation, deselection and atomic rejected edits; implement the optional selected-project boolean and validated accessors until those tests pass.
- [x] 1.2 Verify failed storage and suspended settings preserve prior saved acknowledgement with focused settings tests.

## 2. Desktop policy and feedback

- [x] 2.1 Write failing restart, subsequent-build, stale/cancelled and clear regressions; hydrate saved project policy before report observation without resetting build history.
- [x] 2.2 Persist project/clear actions before applying policy, show saved state and redacted errors, preserve temporary build/controlled-host behaviour, and prove no refresh or alert invalidation occurs on failed save with desktop regressions.
- [x] 2.3 Update import notice and user documentation; inspect the native light/dark UI with isolated synthetic settings and retain reviewable screenshots.

## 3. Verification and review

- [x] 3.1 Run formatting, strict Clippy, full coverage and native checks; require 100% lines/functions/regions without exclusions and record evidence.
- [x] 3.2 Review the complete change for persistence/policy/lifecycle regressions, fix findings, repeat relevant checks, and record the review separately before syncing and archiving.
