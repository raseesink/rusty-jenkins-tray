## Why

Windows native contention testing reproduces stale reads after successful credential deletion when only mutations serialize. The controlled provider experiment in docs/reviews/windows-credential-coordination.md found no failures when individual reads and mutations shared coordination, under both tested persistence modes.

## What Changes

- Coordinate controller-credential and project-build-options loads with the existing process-local mutation mutex.
- Keep conditional checks/writes under their existing single guard without recursively locking; retain native cross-process mutation gating and its drop order.
- Keep read-only operations from acquiring/creating OS mutation artifacts. Preserve identities, persistence settings, public errors, absence classification and zeroization.
- Add deterministic exclusion tests and native contention regressions; retain parallel native smoke assertions and all coverage thresholds.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `controller-credentials`: require consistent process-local coordination of reads and mutations for both credential kinds, while keeping the existing cross-process mutation guarantee.

## Impact

CredentialVault load methods, private coordination helpers, controlled-store tests and ignored fixture-only native credential stress tests. No dependency, settings or native-entry migration; no retry or delayed-absence substitution. The open native-boundary/package-preparation changes remain pending their full validation.
