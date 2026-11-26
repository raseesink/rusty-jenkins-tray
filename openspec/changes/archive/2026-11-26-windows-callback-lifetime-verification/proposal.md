## Why

Hosted Windows run 42429993736 at 1aa140c passes all ordinary and native desktop tests, but strict coverage fails with 26 missed lines, 3 functions and 34 regions. The native toast event registration/removal path has only fake-lease tests; one settings-handoff error regression runs only on Unix.

## What Changes

- Exercise actual Windows toast event registration and one-time retirement without showing a notification or registering a user notification identity.
- Introduce a narrow event-operation seam to verify failed registration/removal, ticket retirement and no repeated removal through the shipping lifetime logic.
- Make the settings-handoff invalid-path regression portable.
- Retain actionable coverage details as CI artifacts when the strict gate fails, without lowering thresholds or excluding source.
- Record terminal hosted evidence and keep actual toast clicks, publisher fixtures and extracted packages as separate acceptance gates.

## Capabilities

### New Capabilities

None. This is a verification/refactoring step with `skip_specs: true`.

### Modified Capabilities

None. The pending windows-toast-activation requirements remain unchanged.

## Impact

Windows native alert event ownership, adapter tests, settings-instance tests, coverage tooling and CI diagnostics. No dependency, permission, deployment-target or product behavior changes. No synthetic event is evidence of positive OS click delivery.
