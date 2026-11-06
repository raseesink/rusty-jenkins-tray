## 1. Stream and publication contract

- [ ] 1.1 Add failing signed-fixture tests for exact/chunked/interrupted streams, truncation/overflow/digest/read failure, controls and destination protection; demonstrate failure before implementation.
- [ ] 1.2 Implement bounded staging/publication and fault-injection regressions for write/sync/publish failures and final-check races; verify temporary cleanup and preservation of competing files.

## 2. Verification and review

- [ ] 2.1 Document the API, read bound, control checks and delivery limits; run fmt, strict clippy and the full 100% production line/function/region/native smoke gate.
- [ ] 2.2 Review/fix boundary findings with regressions and commit review evidence, then sync/archive specs and assess the next update-transport cycle.
