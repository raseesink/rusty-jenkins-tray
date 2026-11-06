## Why

Original Jenkins Tray checks an unsigned .NET-specific version/installer properties file. Rust updates require authenticated version/platform/artifact identity before a network check or download can safely offer a release. Current package manifests record integrity but do not establish publisher trust.

## What Changes

- Define a bounded, strict stable-release JSON manifest and detached Ed25519 signature with an application-specific signing prefix.
- Verify against a caller-supplied out-of-band trusted public key, then validate product/schema, freshness, stable semantic version, artifact target/format, HTTPS URL, size and SHA-256.
- Return immutable verified metadata only for a newer compatible release, and fixed redacted failures for invalid or unavailable metadata.
- Test real signatures, tampering, malformed metadata, boundaries and version/platform selection; preserve full coverage.

## Capabilities

### New Capabilities

- `signed-release-metadata`: Offline authentication and validation contract for Rust update metadata.

### Modified Capabilities

None. Existing development packaging remains unchanged.

## Impact

Portable verification module, tests, Ed25519/SemVer dependencies and release-contract documentation. No network access, desktop controls, file changes, real publisher keys, signing service or installation in this cycle. Later cycles must provision a release trust root/endpoint, fetch bounded metadata, schedule checks and verify artifact bytes before delivery. OS release signing/notarization remains independently required.
