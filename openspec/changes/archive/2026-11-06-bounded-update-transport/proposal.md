## Why

Release metadata and artifact staging are authenticated and bounded, but no HTTP path connects them. Original startup/hourly/manual update parity needs a dedicated HTTPS transport that does not reuse Jenkins authentication and supports controlled release-host redirects.

## What Changes

- Add an explicit feed identity (HTTPS manifest/signature URLs and out-of-band public key) and a dedicated update client with strict TLS, no cookies/authentication/ambient proxies, identity encoding and no implicit retries or redirects.
- Follow at most three redirects per resource, permitting HTTPS same-origin transitions and caller-approved CDN origins, including query-bearing CDN locations.
- Fetch bounded raw manifest/signature bodies under a shared network time budget and authenticate them with the existing verifier.
- Stream artifact responses through existing signed byte verification and non-replacing publication, rejecting wrong status/encoding/length and respecting cancellation/expiry.
- Verify actual HTTPS behavior with a local TLS fixture, including hostile redirects, credentials/cookies, bounds and deadline failures; preserve complete coverage.

## Capabilities

### New Capabilities

- `update-https-transport`: Bounded authenticated update metadata checks and verified artifact transfers over controlled HTTPS.

### Modified Capabilities

None. Pure verification/staging contracts remain unchanged.

## Impact

Release transport module, local TLS test fixtures and documentation; test-only rustls/rcgen dependencies. No production feed/key is provisioned, and no desktop scheduling, startup request, update UI, extraction or installation is enabled. This reusable synchronous client will be called by a later background service.
