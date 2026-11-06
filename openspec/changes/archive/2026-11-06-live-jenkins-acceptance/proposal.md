## Why

The client has extensive HTTP-fixture coverage but lacks proof against a real Jenkins controller. A disposable acceptance test can expose incompatible API assumptions without using production credentials or modifying user instances.

## What Changes

- Add an explicit opt-in Rust acceptance test that owns a pinned Jenkins LTS process, temporary home, loopback listener and synthetic core jobs under a non-root context.
- Verify anonymous and API-token reads/discovery, selected-only polling/cancellation, successful and failed completions, metadata, build submission, observed-number abort and observed-ID queue cancellation. Verify anonymous POSTs require a crumb/session and the client supplies them; authenticated API-token POSTs work without a crumb.
- Require explicit Java/WAR paths, verify the pinned WAR digest/version, bound readiness/action waits, redact reports and clean up owned processes/state even on test failure. Default tests never download or start Jenkins.
- Fix verified production compatibility defects and add focused failing HTTP regressions before corrections, while preserving no-replay and destination checks.
- Document repeatable local/Windows invocation and retain actual macOS evidence. Plugin folders/multibranch, broader supported-version coverage and Windows execution remain separate evidence, not claimed by core-job acceptance.

## Capabilities

### New Capabilities

- `live-jenkins-acceptance`: reproducible isolated real-controller acceptance and honest evidence boundaries.

### Modified Capabilities

None planned; existing client behavior contracts remain authoritative for any compatibility correction.

## Impact

Opt-in integration test/fixtures, runtime pin/checksum, documentation, optional CI wiring and any demonstrated client correction/regressions. No new application dependency, persistent user setting, native vault entry or public controller access. Java and WAR binaries stay outside version control.
