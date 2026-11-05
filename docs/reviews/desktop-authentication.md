# Desktop authentication review

Reviewed implementation `c1a6c28` against all five authentication requirements. Inspected immutable saved-address targeting, status-only presence results, secret draft ownership, masked rendering and undo-state cleanup, stale-result filtering, pending-mutation guards, ordered writes after stop/consumer closure, native service ownership, refresh revisions and three-worker shutdown. Inspected the actual masked fixture-window image in `docs/screenshots/authentication.png`.

Found and fixed a failure-visibility defect: a user could submit credentials, return to the monitor page, and miss a later storage failure because it appeared only in Settings. A gated backend regression reproduced the missing message. The monitor now surfaces the model's redacted credential error while Settings retains its own field-level error. The regression confirms failure causes no monitoring refresh and is visible after navigation; it does not claim that the settings file failed to save.

Validation: 131 default tests and the separately invoked macOS native desktop smoke pass. Both disposable macOS Keychain tests passed, including asynchronous credential-worker save/presence/forget and fresh-provider readback. Clean combined shipping-source coverage is 3641/3641 regions, 261/261 functions and 2451/2451 lines (100% each), without source exclusions. Formatting, Clippy with warnings denied and strict OpenSpec validation pass. Branch coverage, Windows execution and live Jenkins remain unverified.

Credential/file actions remain independent. Endpoint edits do not copy secrets; server removal retains the address-scoped vault entry unless explicitly forgotten first. Application-owned draft/payload buffers zeroize and widget undo history is removed, without claiming that all GUI/OS/HTTP library copies are erased.

Next priority is persisted notification preferences and native notification/sound delivery using the existing build-transition policy. Fuller job details/actions, legacy migration, startup/update handling, actual Windows runtime validation and signed packaging remain part of the full reimplementation.
