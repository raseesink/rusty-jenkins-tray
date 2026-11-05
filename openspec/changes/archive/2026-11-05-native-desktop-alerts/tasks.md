## 1. Settings and payloads

- [x] 1.1 Write failing file/widget tests for delivery defaults, persistence, malformed data and failed-save rollback; implement independent alert/sound controls until they pass.
- [x] 1.2 Write failing payload tests for event identity, Unicode bounds/control sanitization and XML escaping; implement until they pass.

## 2. Background and native integration

- [x] 2.1 Write failing worker tests for explicit authorization, fresh permission checks, bounded queue, invalidation, errors/panic and shutdown; implement until they pass.
- [x] 2.2 Implement macOS UserNotifications and Windows app-specific WinRT adapters with native/error-mapping tests; verify macOS unbundled failures without prompts and signed-bundle query integration, and state Windows verification limits.
- [x] 2.3 Write failing desktop/widget tests for accepted-event delivery while hidden, filters/no replay, preference-only changes, permission controls and cooperative Quit; wire live startup with isolated smoke until they pass.

## 3. Review and completion

- [x] 3.1 Document behavior/limits, pass formatting, clippy, full tests and 100% production line/function/region coverage with real macOS smoke.
- [x] 3.2 Review privacy, asynchronous lifecycle and platform identity; fix findings with regressions and commit review evidence.
- [x] 3.3 Verify requirements, sync/archive specs, commit and reassess the next cycle.
