## 1. Shared process coordination

- [ ] 1.1 Add failing deterministic controlled-store tests for controller and build-options loads versus mutations, read-only native-gate independence and conditional stored/kept behavior; verify tests demonstrate the missing exclusion before the fix.
- [ ] 1.2 Share the existing process guard with public load methods while retaining native mutation-gate ordering and avoiding recursive conditional-write locking; verify all focused credential/import tests and every get_secret call's guard scope.

## 2. Native proof and completion

- [ ] 2.1 Add an ignored generated-entry native contention regression, then verify it and the unchanged parallel native credential suite repeatedly without delayed assertions or scheduling changes; preserve raw failures if the candidate is contradicted.
- [ ] 2.2 Pass formatting, strict Clippy, full instrumented suite/native smokes and 100% production line/function/region coverage; review recursion, lock lifetime, drop order, error/zeroization behavior and platform limits, fix findings with regressions and commit review separately.
- [ ] 2.3 Sync the controller-credentials delta and archive after verifying all requirements and tasks; commit archive, then reassess and resume the dependent native-boundary/package-preparation changes without claiming unavailable macOS evidence.
