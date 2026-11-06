# Update HTTPS transport

## Purpose

Connect authenticated release metadata and verified archive staging through bounded HTTPS requests isolated from Jenkins authentication.

## Requirements

### Requirement: Isolate update network identity and enforce TLS
The update client SHALL create its own transport with certificate/hostname verification, HTTPS-only requests, no cookies, no authentication, no ambient proxies, no automatic retries/redirects/referer or response decompression. Requests SHALL use a fixed app/version user agent and identity encoding. Trusted configuration MAY add roots and DNS overrides but SHALL NOT disable security checks. Feed manifest/signature URLs SHALL be safe absolute standard-port HTTPS URLs on the same origin, with an out-of-band public key.

#### Scenario: Cookie-bearing update response
- **WHEN** a feed response sets a cookie and a subsequent update request is sent
- **THEN** no Cookie, Authorization, Proxy-Authorization or Referer is forwarded

### Requirement: Bound redirect and network work
The client SHALL follow at most three 301/302/303/307/308 redirects per resource. Locations SHALL be single, nonempty, at most 4096 bytes, and free of whitespace/control characters, backslashes, userinfo, fragments and nonstandard HTTPS ports. Relative locations and query-bearing CDN URLs SHALL be supported. Redirects SHALL remain on the resource's initial origin or an explicitly approved HTTPS origin. Downgrades, unapproved origins and ambiguous/missing locations SHALL fail before contacting the next target. A configurable nonzero network budget up to 300 seconds SHALL be shared across all hops and both bodies of a metadata check, covering response-body reads; cancellation SHALL be checked between operations.

#### Scenario: Approved CDN redirect
- **WHEN** an authenticated artifact URL redirects to an approved HTTPS CDN URL containing a query
- **THEN** the request follows without adding authentication/referer and still enforces the original byte-verification contract

#### Scenario: Unsafe redirect
- **WHEN** a response redirects to HTTP, credentials, an unapproved origin or too many hops
- **THEN** it fails explicitly without requesting that target or treating the app as up to date

### Requirement: Authenticate bounded metadata responses
Only status 200 and absent/identity Content-Encoding SHALL be accepted as a complete resource response. Metadata SHALL be read up to 65536 bytes plus one overflow probe; the detached raw signature SHALL be read up to 64 bytes plus one probe and must have exact length 64. Oversized Content-Length or bodies, truncated/failed reads and invalid signatures/documents SHALL fail explicitly. The existing verifier SHALL receive exact bytes and the caller's current time, installed version and requested target. No-update SHALL be returned only after successful authentication/validation.

#### Scenario: Oversized or unauthenticated feed
- **WHEN** a feed exceeds its body bound or has an invalid detached signature
- **THEN** no verified release or up-to-date result is returned

### Requirement: Publish only verified transferred artifacts
Artifact transfer SHALL require a verified release, reject stale/not-yet-valid metadata or pre-cancelled work before networking, and reject a declared Content-Length differing from signed size. Response bytes SHALL flow through existing size/digest/control/staging checks without buffering the archive in memory. Failures SHALL not publish partial bytes or replace existing files. Errors SHALL expose only fixed categories/status codes and nested fixed verification errors, without URLs, keys, bodies or backend error text. No production feed/key, scheduling, extraction or installation SHALL be enabled by this transport layer alone.

#### Scenario: Corrupt or timed-out download
- **WHEN** an artifact body is corrupt, oversized, truncated or times out
- **THEN** verification fails, staging is discarded and no completed artifact is published
