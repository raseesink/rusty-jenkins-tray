## 1. Persistent lifecycle storage

- [x] 1.1 Add failing tests for lifecycle restart/incomplete evidence, bounded retention, corrupt/oversized history, nonregular destinations and I/O failure; verify red tests precede implementation.
- [x] 1.2 Implement fixed-category bounded atomic storage and nonfatal warning adapter; verify storage and injected I/O tests pass without leaking input.

## 2. Launch integration and explanation

- [x] 2.1 Integrate admitted launch transitions under instance ownership; verify preparation failure, window failure/success, duplicates, smoke exclusion and storage failure using native orchestration tests.
- [x] 2.2 Update About and docs to distinguish persistent and memory-only evidence, location/deletion/limits; verify widget regressions and documentation against behavior.

## 3. Verification and review

- [x] 3.1 Run formatting, strict clippy and full tests/100% line-function-region coverage including native macOS smoke; record evidence and platform limitations.
- [x] 3.2 Review changes and fix findings with regressions; document review, then sync and archive the specification.
