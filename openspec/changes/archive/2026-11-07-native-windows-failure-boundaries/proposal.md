## Why

The complete Windows suite and real desktop/vault/package smokes pass, but 28 production regions remain uncovered. Native registry and WinRT failure paths cannot all be induced deterministically through a live OS without races or changing user policy. Their orchestration needs explicit trusted operation boundaries to verify early failure and absence-versus-error behavior.

## What Changes

- Extract small private operation boundaries for Windows alert registration/permission/delivery, login registry reads/writes, and login file ancestor metadata checks.
- Keep native implementations as the shipping defaults and retain their coverage and disposable native smoke tests.
- Inject one operation failure at a time through the same shipping orchestration; verify fixed errors, operation order, no later calls and no false success/absence.
- Preserve all existing public APIs, registration/delivery policy and filesystem semantics. Do not remove error handling, exempt adapters or weaken coverage thresholds.

## Capabilities

### New Capabilities

None. This is a behavior-preserving validation/refactor step (`skip_specs: true`).

### Modified Capabilities

None. Existing native-desktop-alerts and login-launch requirements remain authoritative.

## Impact

Windows native alerts, login registry and file store internals and focused regression tests. No dependencies, settings migration, public feature, permission prompt, production registration or notification-policy change. The existing private-package-preparation change stays open until its remaining platform and coverage gates pass.
