## Context

See proposal.md for motivation. `JenkinsClient` already centralizes one-shot write authentication and CSRF preparation in `send_action`; requests have redirects and transport retries disabled. Queue observations retain unsigned 64-bit IDs, while Jenkins' `Queue.doCancelItem` takes Java `long`. The original `JenkinsService.RemoveFromQueue` suppresses 404 as a historical workaround.

## Goals / Non-Goals

**Goals:** Expose a small tested cancellation boundary that future desktop actions can call without duplicating write policy.

**Non-Goals:** Desktop admission/confirmation and automatic report mutation. No queue lookup or fallback abort from this API.

## Decisions

- Add `JenkinsClient::cancel_queue_item(u64)` beside trigger and abort. Construct the endpoint only from the already validated controller base; taking an arbitrary resource URL would add avoidable validation and retargeting risks.
- Reject zero and values above `i64::MAX` using a dedicated `TriggerError::InvalidQueueId` before networking. Preserve unsigned observations for faithful decoding rather than changing existing read behavior.
- Reuse `send_action` so saved API tokens skip crumbs and anonymous users retain the crumb session, bounds and error handling. Send no form fields.
- Return `Result<(), TriggerError>` with success only for 204, matching [current Jenkins Queue.doCancelItem](https://github.com/jenkinsci/jenkins/blob/master/core/src/main/java/hudson/model/Queue.java). Keep 404 as `Http(404)` rather than inventing a successful already-gone outcome: that response can also hide an unreadable item. Refuse all redirects rather than interpreting Referer-driven historical behavior as success.
- Extend the existing real loopback write fixture to exercise exact paths, boundaries, auth/session reuse, disabled crumbs, preparation failure, status handling, dropped responses and timeout without network dependencies.

## Risks / Trade-offs

- Historical controllers may return other acknowledgements → strict failures are intentional until a supported, verifiable response contract is established; do not silently claim success.
- Queue item starts while cancellation is in flight → retain exact ID and honest 404/uncertainty; never fall back to stopping a build.
- Transport fixtures do not prove live Jenkins or Windows runtime behavior → preserve these verification limits in docs.

## Migration Plan

Additive API only; no settings/data migration or new dependency. Removing the API rolls back this isolated step. Desktop integration follows in a separate cycle.
