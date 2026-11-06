## Why

Observed queue IDs are now retained, but the Rust client cannot cancel queued work. Add a tested controller-level cancellation boundary before wiring the desktop confirmation and shared action worker.

## What Changes

- Add an explicit one-shot queue cancellation API using a captured positive ID within Jenkins' signed 64-bit range.
- Preserve controller context, API-token authentication and anonymous crumb/cookie preparation.
- Accept only HTTP 204; retain 404 and other statuses as redacted failures and transport loss as uncertain, without retries or redirects.
- Document the difference between cancellation acknowledgement and a confirmed final monitoring state.

## Capabilities

### New Capabilities

- `jenkins-queue-cancellation`: controller-level queue cancellation request and honest outcomes.

### Modified Capabilities

None.

## Impact

`src/jenkins/trigger.rs`, existing loopback action fixtures, client documentation and roadmap. No new dependencies. Desktop controls, confirmation, worker admission, automatic cancellation, live-controller verification and Windows runtime proof are outside this technical step.
