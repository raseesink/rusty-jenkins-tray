## 1. Durable interval

- [ ] 1.1 Write failing tests for defaults, range/type rejection, old-document read-only compatibility, restart, preserved configuration and write rollback; implement validated persistence until they pass.

## 2. Settings and scheduling

- [ ] 2.1 Write failing widget/session tests for keyboard editing, invalid/no-op input, save retry, preserved drafts/history and disk-before-worker publication, including simultaneous notification changes; implement Settings and publication until they pass.
- [ ] 2.2 Write failing scheduler/worker tests for custom completion-relative delay, saturating boundaries, idle wake and changed interval repeats; implement while preserving coalescing/non-overlap and default timer tests.
- [ ] 2.3 Document the preference and inspect an actual fixture-window capture of its Settings controls.

## 3. Verification and completion

- [ ] 3.1 Pass formatting, strict Clippy, all tests, clean 100% production line/function/region coverage and macOS native smoke.
- [ ] 3.2 Review migration, error and worker timing behavior; fix findings with regression evidence and commit.
- [ ] 3.3 Verify all scenarios, sync/archive specifications, commit and reassess remaining parity.
