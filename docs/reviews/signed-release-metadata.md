# Signed release metadata review

## Implementation and test evidence

Tests were added before the module/dependencies and failed to compile against the missing verifier. Real fixture signatures subsequently verified all three supported targets. Tests cover exact-byte and domain-prefix authentication, altered bytes/signatures, wrong/invalid/weak public keys, the 65536-byte input boundary, strict JSON/duplicate/unknown fields, product/schema/channel identity, expiry/publication/lifetime boundaries, stable SemVer and installed precedence, all-artifact validation, digest/size/format/URL errors, duplicate targets, missing requested target and redacted failures. The documented JSON fixture is signed and exercised by a regression.

The API receives an explicit out-of-band public key and time; it has no I/O or ambient-clock access. Private wire types cannot escape. Returned metadata is immutable and includes expiry so future transport can recheck it before use. Real publisher keys are neither generated nor embedded. Fixtures use public, deterministic test-only seeds.

## Review finding and fix

The standard URL parser accepted leading/trailing whitespace, internal tabs and backslashes by repairing them, and removed empty userinfo. A new regression failed before correction. Validate the raw signed text before parsing: reject whitespace/control characters, backslashes, empty authority and any authority userinfo marker. Continue to allow uppercase HTTPS schemes, explicit port 443, `@` in path segments and percent-encoded spaces. Unknown ports, credentials, query and fragment remain invalid. All artifact URLs are checked, including unselected platforms.

## Limits and follow-up

This authenticates metadata origin and validates its declared contract; it does not hash downloaded bytes or establish OS code-signing trust. A still-valid signed stale manifest can delay discovering a newer release until expiry; durable highest-seen release state, key rotation/revocation and a real publisher/endpoint are required release-channel decisions. Time is caller-supplied; a wrong clock can cause a safe explicit failure. Windows runtime proof and live update delivery are still absent. Existing development packages remain development packages.

Next update step: bounded artifact size/SHA-256 verification and bounded HTTPS transport that consumes authenticated metadata without forwarding Jenkins credentials, followed by explicit release root/endpoint provisioning and responsive manual/startup/hourly check integration. Extraction/installation and public OS signing remain separate requirements.

## Final verification

Formatting and strict all-target/all-feature clippy pass. The final clean `bash scripts/coverage.sh` run passes the full test suite, native macOS foreground/background/bundled window/tray smoke and native alert integration checks. Production line, function and region coverage is 100%, with no source exclusions. The URL review regression failed before its fix and passes afterward; coverage additionally identified and exercised the no-scheme-delimiter failure path, with NUL/control and malformed-host cases retained. MacOS execution does not establish Windows runtime or real update delivery.
