## Context

The original JenkinsService reads a controller/folder's child jobs, then job metadata and individual build details. Color (including `_anime`) drives health; queueItem.stuck is independent. This library currently has domain state and a tray renderer but no HTTP/JSON boundary.

## Goals / Non-Goals

**Goals:** Real network reads with typed data and testable failure behavior, ready for recursive discovery and polling.

**Non-Goals:** No traversal, build triggering, credential storage, UI thread ownership, or polling in this increment.

## Decisions

- Use reqwest blocking with Rustls and serde/serde_json instead of implementing HTTP/TLS or a custom JSON parser. Reuse one client; a later worker owns blocking calls so desktop events remain responsive. Keep a positive configurable timeout and no redirects. TLS verification stays enabled.
- Expose a builder-based constructor for enterprise trust roots and proxy configuration. Enforce timeout, redirect refusal, and certificate/hostname verification after caller options. Initialization failure is exercised through a genuinely invalid builder without changing the host TLS or resolver setup.
- Request tree-filtered JSON for child lists and snapshots, retaining optional build metadata. Require names, colors, and build numbers where their objects exist; optional fields permit plugin/schema variation. Preserve unknown job classes for future discovery policy.
- Normalize the base URL to a trailing-slash directory. Validate each destination against the same origin and slash-delimited base path before appending api/json. Do not use response-supplied URLs as implicit redirects.
- Limit response reads to four MiB plus one byte to detect oversize without unbounded allocation. Use closed error variants; never retain reqwest errors or response text (which can include credentials/URLs).
- Loopback HTTP fixtures exercise the actual transport, request target/auth headers, error statuses, response truncation, body size and timeout. Tests do not depend on a real Jenkins installation or public internet. Coverage includes all project source with no adapter exclusions.

## Risks / Trade-offs

- [Blocking HTTP on a desktop thread freezes UI] → Document worker-thread ownership and connect it in the polling/shell cycles.
- [HTTP Basic over plain HTTP exposes credentials on the network] → Support existing HTTP installations while recommending HTTPS in user configuration; do not weaken TLS certificate checks.
- [A typed snapshot is not full discovery] → Keep recursive folder/multibranch traversal as the next explicit cycle, preserving job classes now.
- [Fixture coverage does not verify Windows or a live controller] → Keep those runtime checks outstanding until executed.
