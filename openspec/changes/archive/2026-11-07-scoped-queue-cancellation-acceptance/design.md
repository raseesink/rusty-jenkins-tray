## Context

See proposal.md. The current pinned permission profile grants the reader Read on rjt-queued but no Cancel; the builder cannot read it. The job's nonexistent node label prevents execution. Production cancellation already preserves all non-204 statuses as TriggerError::Http.

## Goals / Non-Goals

**Goals:** Verify the actual controller endpoint's permission and identity behavior independently of acknowledgement.

**Non-Goals:** Additional role grants, arbitrary queue control, new application UI or wider plugin provision.

## Decisions

- Extend the existing permission entry point rather than introducing another profile. Reuse its verified seventeen-plugin closure and synthetic accounts.
- Administrator submits the blocked job once. Read the actual positive ID through reader snapshot; after each rejected cancellation independently read the administrator snapshot and assert identical ID plus no last build.
- Pin the actual Jenkins endpoint contract: readable but not cancellable returns 422; hidden or missing returns 404. Cached left-queue IDs remain findable; a repeated cancellation returns 500 because removing that item again fails. Do not assume all authorization rejection is 403 or all retired IDs are absent. Source: https://github.com/jenkinsci/jenkins/blob/jenkins-2.580.2/core/src/main/java/hudson/model/Queue.java (doCancelItem).
- Administrator cancels once, then bounded observation proves absence. Explicit reuse of the cached retired ID returns 500 and proves explicit failure behavior and is a new test action, never an automatic retry.
- Add the acceptance call before its helper exists to establish a failing test compile. Correct production code only if a real incompatibility gains a focused regression first.

## Risks / Trade-offs

- Fast queue execution obscures rejection → use the existing nonexistent-label job and independently inspect identity after every denial.
- Acknowledgement mistaken for final state → separately observe absence and no completed build.
- Controller-version-specific status → record the pinned version and preserve explicit status instead of generalizing other versions.

## Migration Plan

No runtime settings or dependency changes. Existing explicit permission invocation/manual CI gains assertions; reverting the test extension restores the previous acceptance profile.
