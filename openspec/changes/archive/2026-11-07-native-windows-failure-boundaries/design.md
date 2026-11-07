## Context

See proposal.md for motivation. Windows alerts currently mix registration, WinRT calls and error policy in each public method; login reads similarly mix registry calls with absence classification and decoding. FileStore uses two different metadata operations while checking missing ancestors. Existing disposable registry, credential, desktop and extracted-package smokes supply real success-path evidence. Missing regions are recorded in the private-package-preparation review.

## Goals / Non-Goals

**Goals:** Exercise the same shipping orchestration for every injected primitive failure, preserve operation ordering and short-circuit behavior, and keep the real native calls covered by native tests.

**Non-Goals:** New public interfaces, global mock switches, new dependencies, new permissions or notifications, changes to public error categories, or claiming injected faults prove visible OS presentation.

## Decisions

- Use small private operation traits/callbacks owned by the relevant module. Native wrappers forward individual registry/WinRT calls; orchestration performs error classification and redaction. Associated handle types permit recording fixtures without constructing invalid native handles. Keep callbacks narrower where only metadata lookup is required.
- Alert operations cover key open/create, each registration value write, notifier creation/permission query, XML document creation/load, toast creation and submission. Only explicit permission requests create identity. Tests fail at each step and assert no later operation occurred; sending is never retried.
- Login registry operations cover opening/creating the key, reading/writing/deleting the exact value. Preserve missing-key/value versus failed-read distinctions, strict decoding and readback performed by Backend. Use isolated native keys to verify the actual wrappers and injected failures to verify propagation after an earlier native success.
- File ancestor tests control metadata lookup through the same ancestor walk. Verify directory acceptance, missing-parent continuation and propagation of permission/I/O failures; do not convert unreadable ancestors into absence.
- Reject generic error-conversion-only tests as proof of orchestration. Each failure case must invoke the operation boundary used by the shipping path and assert visible result and permitted side effects. Keep native adapters within measurement and maintain real smoke tests.
- Prefer deterministic operation faults over OS-wide notification policy changes, ACL changes on user keys, resource exhaustion or timing races. These alternatives are unreliable or affect unrelated user state.

## Risks / Trade-offs

- An overly broad abstraction could hide native behavior: keep traits private and primitive-sized, and review exact native call/argument parity.
- Fault fixtures could omit a shipping operation: assert complete success traces, every failure prefix and adapter coverage; inspect line and region reports as well as totals.
- Refactoring native adapters could change registration or privacy policy: bracket with existing full tests, native smoke and explicit trace assertions for request versus check and bounded/redacted data.
- macOS validation remains unavailable locally: record that limit and do not close the separate private-package-preparation change without its required producer smoke.

## Migration Plan

No persisted data or public API migration. Add failing focused tests, extract one boundary at a time, run focused/native tests and strict checks, then inspect coverage and review the diff. Revert internal extraction if parity fails; never relax thresholds or delete failure handling to complete the change.
