## 1. Secure options and submission

- [x] 1.1 Write failing vault tests for validation, exact/case/encoded identity isolation, independent controller credentials, corruption/backend errors, native round-trip and redaction; implement until they pass.
- [x] 1.2 Write failing HTTP/source tests for encoded body fields, cause-only/absence, API and anonymous CSRF behavior, no request on option load failure and one-shot transport failure; implement until they pass.

## 2. Desktop editing and lifecycle

- [x] 2.1 Generalize credential command payloads while preserving worker regression tests; add failing options model/widget tests for presence, masking, replacement/forget, stale results, failure and draft/undo cleanup; implement until green.
- [x] 2.2 Add failing desktop/session tests for card keyboard access, no refresh/POST on option saves, captured identity, mutation/build guards, close/removal/navigation and responsive Quit; wire native services and implement until green.
- [x] 2.3 Inspect an actual fixture-window editor screenshot and document options behavior/retention and verification limits.

## 3. Verification and completion

- [x] 3.1 Pass formatting, strict Clippy, all tests, native vault/macOS desktop smoke and 100% production line/function/region coverage without exclusions.
- [x] 3.2 Review identity, secret handling, CSRF and lifecycle behavior; fix findings with regressions and commit evidence.
- [x] 3.3 Verify scenarios, sync/archive specs, commit and reassess remaining parity.
