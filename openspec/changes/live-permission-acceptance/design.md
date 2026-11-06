## Context

See proposal.md. Existing live tests verify a pinned core and sixteen-plugin hierarchy under permissive authorization. JenkinsClient retains explicit HTTP errors; Poller keeps prior snapshots on read failure; NotificationState must not hide uncertainty under acknowledgement. Matrix Authorization 3.3 requires Jenkins 2.528.3 and ionicons-api 94, already present in the hierarchy closure. Public typed PermissionEntry and AuthorizationMatrixProperty APIs support the needed grants.

## Goals / Non-Goals

**Goals:** Establish actual authorized inventory, denied/allowed build behavior and stale/recovery policy on the current production path.

**Non-Goals:** User instances, a general script-control interface, LDAP/SSO/group-role certification, SCM scanning or new application permissions UI.

## Decisions

- Keep the existing sixteen-plugin pin unchanged. Add a permission manifest with those exact entries plus verified matrix-auth 3.3. Let PluginSet select the manifest/bootstrap explicitly; copied bytes and active loaded versions retain current checks. Existing entry points select their prior profile.
- Bootstrap the existing fixture user as administrator, plus synthetic reader and builder accounts/tokens. Global grants give those scoped accounts Overall/Read only; per-item properties grant reader Job/Read on success and queued jobs and builder Job/Read+Build on success. The reader retains Job/Discover on success during read revocation so the selected endpoint reports forbidden rather than silently changing identity. Other jobs/containers stay hidden. Authenticate the unique readiness probe with the fixture administrator because anonymous Overall/Read is now denied.
- A fixture-owned scheduled task accepts only fixed revoke/restore markers through the temporary home. It replaces only the synthetic success-job property under SYSTEM context and writes an acknowledgement/failure marker after saving. The Rust test waits for that acknowledgement before requests. No controller URL, PID, script text or arbitrary job name is accepted by this control boundary.
- Verify the denied submission before the allowed builder request, then observe build #1. Persist the reader's selected success job and acknowledgement in isolated application settings, poll through JenkinsSource/mock vault, revoke access, and verify retained raw evidence plus explicit error/uncertain tray/no false events. Restore and verify fresh same-build recovery with unchanged saved bytes and no replay.
- Add explicit permission provisioning and manual workflow step; fixed-stage logs retain versions/counts only. Re-run existing core/hierarchy profiles to detect accidental coupling and preserve the inherited cleanup boundary.

## Risks / Trade-offs

- Inventory filtering mistaken for incomplete traversal → independently compare reader/builder/admin visible sets and test direct hidden/forbidden endpoints separately.
- Permission mutation races reads → publish fixed control acknowledgements only after property replacement/save and bound waits.
- Permission setup hides startup identity → authenticate only the owned readiness probe; anonymous denial remains an explicit acceptance control.
- Acknowledgement masks lost access → exercise the real stale report through notification/tray policy and compare snapshots, timestamps and saved bytes.

## Migration Plan

Application settings and dependencies do not change. The new profile is opt-in with a separate pin; existing profiles and ordinary tests remain available. Demonstrated production corrections require focused regression tests before changes.
