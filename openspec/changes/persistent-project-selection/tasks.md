## 1. Configuration transactions

- [ ] 1.1 Write failing tests for normalized multi-server CRUD, endpoint relocation, independent individual/bulk/clear selection, invalid batch rollback, restart and corrupt/unsupported documents; capture the red run.
- [ ] 1.2 Implement validated configuration and versioned atomic storage, including directory creation and redacted errors; verify real-file restart/overwrite/failure tests and concurrent complete-document reads.

## 2. Quality

- [ ] 2.1 Run formatting, Clippy, all tests, 100% line/function/region coverage and strict OpenSpec validation; document ownership, file format, failure semantics and remaining native credential/UI work.
