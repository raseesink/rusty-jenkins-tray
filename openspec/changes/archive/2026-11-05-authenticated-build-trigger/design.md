## Context

See proposal.md for motivation. Existing JenkinsClient is synchronous and constrained to one origin/context, and vault.client resolves current API tokens. Desktop ticks worker state on the event thread. Production services are assembled in desktop/native.rs; smoke is isolated. The original JenkinsService.RunBuild posts to build?delay=0sec. Jenkins documentation specifies API-token CSRF exemption and session-cookie-bound anonymous crumbs (https://www.jenkins.io/doc/book/security/csrf-protection/).

## Goals / Non-Goals

**Goals:** End-to-end explicit job submission with testable HTTP and desktop lifecycle; no secret-bearing errors or accidental duplicate POSTs.

**Non-Goals:** Parameter forms, project build tokens/cause, queue progression/cancellation and live-controller verification. These remain roadmap work; acceptance does not imply a build completed.

## Decisions

- Add JenkinsClient::trigger_build with a closed TriggerError. Validate job URL before any request. Disable reqwest retries globally, retain timeout/TLS/redirect policy, and enable transient in-memory cookie support. API-token clients POST directly; anonymous clients GET crumbIssuer/api/json then POST with crumb/cookie, treating only crumb 404 as absent.
- Parse a bounded crumb body and validate header name/value, rejecting reserved auth/routing/framing/cookie headers. Only 201/202 mean accepted; POST transport failure is explicitly uncertain. Do not follow Location or deserialize build response bodies.
- Add desktop build actions model with injectable Send+Sync backend and one owned join handle. Start only when the current configuration selects the exact job, block a second request, poll is_finished nonblocking and join completed work. Store outcome under original JobKey. No command queue or retry loop: each explicit activation has one worker and one POST maximum.
- Production backend resolves a fresh vault client per operation. Share the validated relative project URL construction used by navigation so action paths cannot escape context. Native startup injects the backend; smoke and default test desktops do not get a live submitter.
- Desktop renders Run build and identity-scoped progress/result, requests refresh on acceptance, and includes build completion in cooperative Quit. Drop joins any remaining thread as cleanup, consistent with existing workers.

## Risks / Trade-offs

- [Response lost after acceptance] → uncertain feedback tells users to inspect Jenkins; never replay automatically.
- [Settings/vault changes race a submission] → capture address/job at activation; resolve the address's current vault entry on its worker; never retarget.
- [Anonymous CSRF preparation adds a request] → bounded GET; token-authenticated clients avoid that dependency via documented exemption.
- [Parameterized job rejects plain build] → expose failure; parameter-entry support is a separate capability.

## Migration Plan

No persisted schema change. Rollback removes build controls and client/model changes; existing configuration/vault entries remain valid.
