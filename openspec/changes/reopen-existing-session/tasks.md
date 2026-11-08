## 1. Scoped reveal handoff

- [x] 1.1 Write failing mailbox/cross-process tests for coalescing, distinct/aliased targets, reserved suffix, invalid artifacts, filesystem failures and owner exit; implement guarded request submission and consumption until they pass.
- [x] 1.2 Write failing native startup/logic tests for duplicate foreground submission, silent background duplicates, hidden-owner Open, failure-only reveal, shutdown suppression and retained ownership/state; implement native wiring without changing smoke isolation until they pass.

## 2. Quality and review

- [x] 2.1 Pass formatting, strict Clippy, complete macOS/native suite and unchanged 100% production line/function/region coverage plus complete Windows source check; record limits accurately.
- [x] 2.2 Review artifact handling, settings identity, service lifetime and one-shot failure behavior; fix findings with regressions and commit review.
- [ ] 2.3 Sync and verify the lifecycle delta, archive and commit; update the next notification/platform assessment while preserving outstanding native evidence gates.
