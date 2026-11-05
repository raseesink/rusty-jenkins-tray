## 1. Preferences and activity

- [x] 1.1 Capture failing version-upgrade/validation/restart tests; implement explicit version-two preferences while preserving version-one read compatibility and atomic rollback.
- [x] 1.2 Capture failing real-widget preference tests; implement immediate durable controls, nearby errors and committed-state checkbox rollback.
- [x] 1.3 Capture failing session tests; apply committed filters without extra preference-only refresh, retain bounded recent activity and verify mute/re-enable, acknowledgement/obsolete silence and clear-without-replay.

## 2. Verification

- [x] 2.1 Pass the full suite, native desktop smoke, 100% shipping-source line/function/region coverage, formatting, Clippy and strict OpenSpec validation.
- [x] 2.2 Inspect rendered preferences/activity views, document schema upgrade and native-delivery limits, and reassess the next native-alert step.
