## Context

See proposal.md. Packaging already produces a macOS app ZIP and Windows x64 portable ZIP, but development ad-hoc/unsigned artifacts do not establish publisher identity. The legacy C# updater compares a .NET version and installer URL without a signature. No Rust update endpoint or publisher key exists in this checkout.

## Goals / Non-Goals

**Goals:** A reusable portable trust boundary with exact byte authentication, bounded parsing, deterministic freshness/version/platform decisions and redacted errors.

**Non-Goals:** End-user update checks, real key generation/storage, endpoint selection, downloads, artifact hashing, extraction, installation, OS signing or UI changes.

## Decisions

- Detached Ed25519 with strict verification using ed25519-dalek 2.2.0's documented API. Sign a domain-specific prefix plus raw UTF-8 JSON, not a parsed/re-serialized representation. This avoids canonical-JSON ambiguity and accidental cross-protocol reuse. Metadata never supplies the trusted key. Use fixed test-only seeds for actual signatures; no real release key is generated.
- Strict serde structs reject unknown/duplicate fields; parse only after signature verification and a 64 KiB size cap. Reject all unsupported targets/fields rather than silently ignoring a future protocol. Reuse semver 1.0.28 for numeric precedence; stable feed versions exclude prerelease/build identifiers while installed development versions remain valid SemVer inputs.
- One manifest binds all supported platform artifacts. Validate every artifact and reject duplicate targets before selecting. Infer the permitted ZIP format from the target; return a private-field verified value with read-only accessors. Reject ambiguous URL text (whitespace/control characters, backslashes, empty authority and userinfo) before using the existing reqwest URL parser; perform no request.
- Caller supplies current Unix seconds so tests are deterministic and the verifier has no ambient clock. Limit signed metadata lifetime to seven days. Current installed version prevents downgrade offers, but a still-valid signed older manifest can delay discovery of newer releases until expiry; durable highest-seen metadata and key rotation are future release-channel decisions.
- Fixed error enum separates size, signature, document, identity, freshness, release/current version, invalid-artifact and missing-target outcomes. Never return unverified wire structs or parser errors.

## Risks / Trade-offs

- Compromised trusted signing key → release process must provision keys securely and provide rotation/revocation before public rollout; this cycle accepts an explicit key but provisions none.
- Incorrect local time or an offline stale feed → explicit freshness failure, not an up-to-date claim.
- Valid signed URLs may still redirect or serve incorrect bytes → later transport must constrain redirects and enforce the declared size/digest before any extraction or execution.
- Signatures establish metadata origin only → retain separate OS signing/notarization and extracted-artifact tests.

## Migration Plan

No startup networking or configuration changes. Subsequent update transport consumes this API only after a trust root/endpoint is explicitly provisioned. Existing development packages cannot be advertised as trusted public releases merely by listing them in metadata.
