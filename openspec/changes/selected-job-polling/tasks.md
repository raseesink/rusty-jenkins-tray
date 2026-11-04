## 1. Refresh and worker

- [ ] 1.1 Write failing tests for selected-only refresh, stale/error/recovery, cancellation rollback, scheduling, coalescing/request IDs and worker stop/error lifecycle; capture the red run.
- [ ] 1.2 Implement refresh state and the background worker; verify deterministic time/state tests and gated real-thread tests, including the real 15-second timer.
- [ ] 1.3 Connect the vault/Jenkins source with per-batch caching; verify real HTTP authorization, credential rotation and independent job/client failure handling.

## 2. Quality

- [ ] 2.1 Run formatting, Clippy, all tests, 100% line/function/region coverage and strict OpenSpec validation; document cancellation/selection ownership and remaining application work.
