# Bounded update HTTPS transport review

## Reproduction and implementation evidence

Tests were written before the module and failed against the missing transport API. A real rustls loopback server, reserved `.test` hostnames, trusted DNS overrides and ephemeral rcgen roots/leaf certificates exercise the production reqwest path. The fixture explicitly resets accepted sockets to blocking mode on macOS; short-lived certificates satisfy platform validity policy without weakening verification. No fixture keys or certificates are retained in the repository or installed into system trust.

Fifteen transport tests cover signed checks and approved query-bearing CDN downloads, all standard GET redirect statuses, three-hop success/four-hop failure, unsafe/unapproved/missing/duplicate/invalid Locations, raw metadata/signature bounds and authentication, no-update after validation, HTTP/encoding errors without replay, TLS root/hostname rejection, cookies/header isolation, shared metadata/signature deadlines, chunked archives, artifact integrity/length/read failures, staged cleanup and cancellation.

## Findings and fixes

1. **Nested query URL misclassified as authority.** A safe same-origin `?next=https://user@elsewhere.invalid/path` failed before the fix because the parser searched for `://` anywhere. Parse only an actual URI scheme or protocol-relative authority; nested URLs stay in query data. The failing regression now passes for both query-only and relative-path references, without requesting the nested origin. Actual userinfo and browser-style repairs remain rejected.
2. **Body error hid a stop condition.** Compose the pre-read checkpoint with the read, then observe cancellation/deadline even if I/O fails. An observed stop condition takes precedence over a generic metadata body error. The regression advertises bytes that never arrive, cancels after headers and confirms cancellation wins over the truncated read. The final metadata-authentication gate retains its checkpoint through the same explicit result composition.
3. **Artifact network failure coverage.** Add actual HTTPS chunked success, stalled artifact reads, HTTP/encoding failures and existing-output preservation. These go through the verified staging API and inspect the directory for absence of partial output.

## Limits and next work

The transport does not contain a real production feed, publisher key, automatic startup request, schedule, UI or installer. TLS roots and release-signing public keys are distinct trust inputs; no Jenkins transport/vault is used. Ambient proxy credentials are deliberately not used. Queries in redirect URLs can contain CDN tokens and are never echoed in returned errors.

Cancellation is cooperative. Request/response-body work has a shared monotonic budget; filesystem operations are not forcibly interrupted by that budget. Metadata/artifact verification does not establish ZIP safety or OS publisher identity. Local macOS TLS/native smoke results do not establish live release-host compatibility or Windows execution.

The user-prioritized next cycle is UI polish: remove the tagline and save header space, redesign buttons and soften light mode with color accents. Background update orchestration and release root/feed provisioning follow that visual cycle.

## Final validation

Formatting and strict all-target/all-feature clippy pass. The complete coverage script, including native macOS foreground/background and signed-bundle smoke plus native alert error-path tests, passes: 9393 regions, 666 functions and 6175 lines, all 100%, without production-source exclusions. Sandbox execution could not bind fixture sockets; the successful gate ran with native/socket access.
