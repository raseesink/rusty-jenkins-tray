## Context

See proposal.md. Pure metadata and archive staging APIs already enforce signatures, schema/freshness, SemVer and exact archive bytes. reqwest 0.13.5 provides strict TLS, explicit roots/DNS resolution, no-retry/no-redirect policies and per-request total timeouts covering streamed bodies. Jenkins clients are separate and may contain credentials/cookies.

## Goals / Non-Goals

**Goals:** Real reusable HTTPS checks/downloads with deterministic transport policy, bounded reads and safe CDN redirects, tested with actual TLS.

**Non-Goals:** Provisioning a real feed/publisher key, application startup networking, UI/background workers, release signing, installation or native Windows runtime proof.

## Decisions

- New `release::transport` module owns a dedicated reqwest client. Expose trusted network options for additional certificate roots, DNS overrides and approved redirect origins rather than accepting an opaque credential-bearing ClientBuilder. Default network budget is ten seconds, configurable in (0,300s]. No environment proxy use; enterprise proxy configuration remains separate work.
- A feed binds same-origin safe manifest/signature URLs and an out-of-band key. Artifact initial URLs come only from VerifiedRelease. Manual redirects parse actual URI-reference scheme/authority boundaries, keeping nested URLs in a relative query distinct from authority credentials. They permit the initial origin plus configured pure HTTPS origins; query strings on redirect targets support release CDN download URLs. Never forward referer/auth/cookies; retain normal TLS checks on every hop.
- Share one monotonic start/budget across a metadata operation. Give each request only the remaining budget and checkpoint before requests/body reads, and observe controls after body reads even on I/O failure so cancellation/deadline categories take precedence over a generic metadata body error. reqwest total response timeout covers stalled/trickling bodies; filesystem synchronization remains outside a hard network deadline and cancellation remains cooperative.
- Bound metadata/signature reads independently with one overflow probe and reject advertised excess lengths early. Refuse non-200 final responses and any non-identity encoding. Feed exact bytes to the existing verifier. Artifact responses stream directly into verified staging; preserve its final control/publication checks and redacted errors.
- Use test-only rustls server fixtures, ephemeral short-lived certificates/keys generated only in test memory and DNS overrides so requested URLs retain real HTTPS port/hostname policy. Test certificate rejection, redirect chains/CDN approval, headers/cookies, body limits/timeouts, signatures and file publication. No invalid-certificate test shortcut exists in production.

## Risks / Trade-offs

- Corporate proxies are ignored → explicit update failures rather than ambient proxy credentials; proxy support needs a separately reviewed trusted configuration.
- A redirect endpoint with a query may contain private CDN tokens → never echo it in errors/diagnostics.
- A blocked request/file operation cannot be synchronously interrupted by AtomicBool → bounded network requests and later background-worker shutdown policy are still required.
- TLS/fixture tests establish local behavior, not live publisher availability or Windows execution.

## Migration Plan

No settings migration or automatic requests. Later service wiring supplies approved release infrastructure, offloads synchronous work, and adds manual/startup/hourly triggers while preserving monitoring.
