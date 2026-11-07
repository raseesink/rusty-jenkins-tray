## Why

Authenticated archives and private preparation now pass both platform gates, but neither proves native publisher trust. A future installer needs an owned package that has passed native signature policy and an independently configured publisher identity check.

## What Changes

- Add explicit publisher policy with a pinned macOS Developer ID team and Windows signer-certificate SHA-256, supplied by trusted application configuration rather than release metadata.
- Consume a prepared owner into a separate publisher-verified owner only after native trust, publisher pin and final freshness/cancellation checks pass.
- Add bounded native macOS signature/Gatekeeper and Windows Authenticode verification, with fixed errors and deterministic operation/failure tests.
- Verify actual development packages are rejected as publisher-untrusted; retain explicit release-fixture gates for positive native publisher evidence when signing identities are provisioned.

## Capabilities

### New Capabilities

- `native-package-publisher-verification`: native trust and independent publisher pin validation over owned prepared packages.

### Modified Capabilities

None. Preparation remains structural evidence; desktop downloads still publish archives only.

## Impact

Release ownership APIs, native verification adapters, subprocess lifecycle tests and delivery documentation. Preserve the project-wide unsafe-code prohibition. No installer, app replacement, release trust provisioning, automatic download or new desktop action in this cycle. Development builds remain unconfigured for public publisher trust.
