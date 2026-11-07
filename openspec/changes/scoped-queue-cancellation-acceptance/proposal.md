## Why

The real restricted-controller profile proves build permissions but not queue cancellation. A readable item without Cancel permission and a hidden item must remain queued after rejected requests; HTTP errors must never imply cancellation.

## What Changes

- Exercise production cancellation against an administrator-submitted, deliberately blocked queue item in the existing permission profile.
- Verify readable/non-cancellable rejection, hidden-item rejection, retained exact identity and no completed build after each denial.
- Verify administrator acknowledgement followed by observed queue absence, and rejection of the retired ID without replay or substitution.
- Retain fixed evidence, existing pins/roles/ownership, macOS execution and explicit Windows limits.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-jenkins-acceptance`: require real scoped queue denial and observed authorized cancellation.

## Impact

Existing explicit permission acceptance and documentation only; no new plugin, application dependency, settings or native-secret access. Production corrections require a demonstrated failing regression. Windows runtime, SCM scanning and public delivery remain separate work.
