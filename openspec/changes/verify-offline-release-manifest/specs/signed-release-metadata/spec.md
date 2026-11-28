## ADDED Requirements

### Requirement: Verify the complete local signed release set

The offline release command SHALL accept an expected stable release version, the exact manifest bytes, a detached raw Ed25519 signature, an independently trusted public key and one local ZIP for each declared target. It SHALL authenticate and validate the metadata using updater rules without applying installed-version comparison, then check exact target-set equality, version, archive bytes and package structure. It SHALL fail on outdated metadata through completion of inspection. It SHALL report failures without echoing paths, key material, URLs or payloads. Verification SHALL perform no network access or publication and SHALL leave all supplied files unchanged.

#### Scenario: Verify the release after signing

- **WHEN** a maintainer supplies fresh signed metadata, the trusted key, and exactly the ZIPs bound by the signed target set and expected version
- **THEN** verification succeeds independently of the maintainer's host platform

#### Scenario: Refuse an incomplete or mismatched release

- **WHEN** an input archive is missing, extra, repeated, structurally invalid or differs from the signed bytes, or the manifest, signature, key, version or validity fails validation
- **THEN** verification fails without claiming success
