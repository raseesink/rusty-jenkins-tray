# Authenticated build triggering review

## Scope

Reviewed Jenkins POST construction, token exemption and anonymous crumb sessions, cookie lifetime, header/path confinement, uncertain outcomes and replay policy. Reviewed current-vault resolution, captured job identity, one-in-flight gating, UI activation/feedback, refresh revisions, settings changes and cooperative shutdown. Compared original JenkinsService.RunBuild and current Jenkins CSRF/remote API documentation.

## Findings and fixes

- Direct client callers could target the controller root or include traversal hidden behind encoded separators. Added failing direct-API regressions, then shared relative job-reference validation with navigation and checked the already-confined job URL before preparation or POST. Valid encoded branch paths remain unchanged.
- The initial crumb-header deny list omitted proxy routing headers. Added failing regressions and now reject Forwarded, X-Forwarded-*, X-Original-URL, X-Rewrite-URL and Proxy-Connection as well as authentication, host, cookie and framing/hop headers. Whitespace-only crumb values are rejected.
- Application-owned crumb bodies and token strings now zeroize on drop; the HTTP header is marked sensitive. HTTP/cookie libraries may still retain copies until the per-action client is dropped; no cookies are persisted.
- Added an actual delayed-response POST timeout test proving uncertain outcome/no replay, and a focused-button Enter activation test. Existing tests cover dropped POST responses, non-followed redirects, exact paths/authentication, crumb/session propagation, malformed/oversized/truncated preparation, vault failure without anonymous fallback, duplicate submission, panic and responsive exit.

## Evidence and limits

Targeted HTTP, backend and widget tests, formatting and strict Clippy pass. The clean full suite and both real macOS native smoke tests pass. Production coverage is 4723/4723 regions, 336/336 functions and 3166/3166 lines (100% each), without source exclusions. Branch coverage is not measured. Tests contact only disposable local HTTP servers or injected sources/vaults, never external Jenkins or existing secure-store entries. Native smoke provides no build submitter. Windows runtime and live Jenkins authorization/plugin compatibility remain unverified locally. Standard build acceptance is not queue execution or completion, and parameter forms/project tokens remain follow-up work.
