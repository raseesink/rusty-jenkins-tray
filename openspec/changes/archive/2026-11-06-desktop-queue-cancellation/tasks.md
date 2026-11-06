## 1. Captured queue action

- [x] 1.1 Add failing tests for queue target eligibility and worker/source APIs, then implement exact observed target capture, shared admission and controller-only cancellation; verify pure/worker and loopback vault tests pass.
- [x] 1.2 Add failing desktop tests, then implement queue confirmation, revalidation, mutual prompt replacement and dismissal on close/navigation/hide/removal/Quit; verify keyboard/mouse, stale/error/missing/unsupported-ID and same-frame regressions pass.
- [x] 1.3 Add operation-specific queue progress/results, including unavailable-item and uncertain feedback; verify captured identity, refresh-on-acknowledgement, unchanged raw observations, shared busy state and responsive shutdown in worker/session tests.

## 2. Verification and review

- [x] 2.1 Update desktop documentation and roadmap, render and inspect a native fixture confirmation, and retain a screenshot; verify instructions and image match implemented behavior without accessing user settings or credentials.
- [x] 2.2 Run formatting, strict Clippy, full suite, native macOS smoke and clean 100% line/function/region coverage without source exclusions; record evidence and platform limits.
- [x] 2.3 Review the implementation against the spec, fix findings with regression tests and commit review evidence before syncing and archiving.
