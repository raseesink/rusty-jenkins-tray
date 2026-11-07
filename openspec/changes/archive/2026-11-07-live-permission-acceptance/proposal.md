## Why

Core and hierarchy acceptance currently use a permissive loopback fixture. Real scoped access is still unproven: users need hidden inventory to be handled honestly, denied writes not to replay, and saved jobs to remain visibly stale when permission changes.

## What Changes

- Add a separately selected permission profile with pinned Matrix Authorization 3.3 and the existing verified plugin closure, without changing core/hierarchy profiles.
- Bootstrap synthetic admin, read-only and scoped-builder API-token users. Anonymous access lacks Overall/Read; per-item read/build grants constrain inventory and actions.
- Verify production discovery of authorized inventory, explicit direct-read and write rejection, one allowed build and observed completion without side effects from denied submission.
- Use a fixed, file-signalled control inside the owned fixture to revoke and restore one reader's job access. Verify production polling retains saved selection/prior snapshots, reports stale uncertainty even under acknowledgement, suppresses false notifications and recovers without replaying builds.
- Extend explicit provisioning/docs/manual CI and retain actual macOS evidence. Correct demonstrated production defects only after focused failing regressions.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-jenkins-acceptance`: real scoped permissions, filtered inventory, denied actions and permission-change stale/recovery evidence.

## Impact

Ignored acceptance entry point, selected plugin manifest/bootstrap, owned test-control protocol, manual workflow and docs; production client/polling/policy code only if an actual incompatibility is found. No user controller, native credentials, new application dependencies or SCM checkout. Windows execution, broader permission schemes and signed delivery remain open.
