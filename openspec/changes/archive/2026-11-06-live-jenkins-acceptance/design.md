## Context

See proposal.md. JenkinsClient exposes discovery/snapshot and run/abort/queue actions; JenkinsSource/Poller provide selected-only monitoring. Tests currently use loopback HTTP fixtures. The host has no Java runtime. Official Jenkins metadata identifies LTS 2.580.2; its published SHA-256 is d98032d2401c540a35613a82ed358921fcf3166d5e6eaaaf60a7941845be3251. Java 25 is supported. Runtime downloads belong in ignored .toolchain, not in the test or version control.

## Goals / Non-Goals

**Goals:** Exercise actual production requests and observe real outcomes; keep lifecycle and synthetic data under test ownership across macOS/Windows.

**Non-Goals:** User controllers, public listeners, native credentials, plugin installation, broad version certification or changing build parameter/Claim scope.

## Decisions

- Use a Rust ignored integration test with explicit local Java/WAR paths, digest preflight and a pinned manifest. Bootstrap uses an init Groovy script and no plugins. A temporary home, child-process guard and loopback port plus unique display-name nonce establish ownership before requests. Reject missing/invalid inputs before spawn. Jenkins runs under /rjt with inbound agents disabled.
- Configure a local-only permissive authorization strategy with a synthetic realm/user/API token, keeping the normal crumb issuer enabled. This allows separate anonymous crumb/session and authenticated API-token cases against one owned instance. Invalid-token and no-crumb controls prevent accidentally proving only unsecured requests. Token material stays inside the temporary home and mock vault.
- Create success, failure, running and permanently label-blocked core jobs. Use platform shell/batch steps; own the full process tree so build children are terminated on failed tests. API calls never target outside the generated loopback base. Bound all HTTP calls, readiness and observation loops. Wait for completed results after POST acceptance.
- Use production JenkinsSource with an isolated mock vault and a recording adapter to verify selected-only polling/cancellation. Real production methods perform all positive build writes; raw HTTP is limited to readiness/identity and negative CSRF controls.
- Record fixed pass stages and runtime versions, retaining no raw controller logs/tokens in reports. Confirm panic-unwind cleanup and listener removal. Optional CI wiring must remain explicit and pinned; lack of a connected Windows runner stays an evidence gap.

## Risks / Trade-offs

- Port reservation races → verify child liveness and unique fixture identity before writes; fail rather than using an unrelated listener.
- Build children survive Java exit → separate owned Unix process group / Windows taskkill tree and bounded kill/reap cleanup.
- Slow startup or transitions → generous bounded deadlines and fixed-stage failures, without replaying a possibly accepted POST.
- Core-only acceptance overclaimed → record exact version/platform and retain plugin/version coverage gaps.

## Migration Plan

Application settings are unchanged. Developers provision verified artifacts locally and explicitly opt in; default/native coverage gates remain independent. Removing the harness removes test tooling only, except separately regression-tested production compatibility fixes.
