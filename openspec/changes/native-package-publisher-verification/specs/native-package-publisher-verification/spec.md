## Purpose

Establish native platform trust and an independent publisher identity match over an owned prepared application before later explicit installation.

## ADDED Requirements

### Requirement: Require independent publisher policy
Verification SHALL require explicit trusted publisher configuration separate from downloaded release metadata: an exact macOS Developer ID team or Windows signing-certificate SHA-256 fingerprint. Missing, malformed or wrong-platform policy SHALL fail closed. A valid metadata signature or development signature SHALL NOT supply, override or satisfy this policy.

#### Scenario: Release declares its own signer
- **WHEN** downloaded data contains a signer identity but trusted publisher policy is absent
- **THEN** no publisher-verified owner is returned

#### Scenario: Native trust succeeds for another publisher
- **WHEN** the platform accepts the signature but its publisher differs from the configured identity
- **THEN** verification fails without installation or launch

### Requirement: Verify the owned application with native platform policy
Verification SHALL consume the existing prepared application owner, check the host platform, and retain that same private tree on success. macOS SHALL require valid complete app signatures, the expected application identifier and Developer ID team, and successful native execution assessment. Windows SHALL require valid embedded Authenticode trust for the fixed application executable and an exact signer-certificate SHA-256 match. Catalog-only, unsigned, ad-hoc, invalid, ambiguous or untrusted results SHALL fail closed. Verification SHALL NOT treat an arbitrary caller-supplied path or fixture verdict as native production approval.

#### Scenario: Development package
- **WHEN** the current ad-hoc macOS app or unsigned Windows portable package is verified
- **THEN** it is rejected rather than marked publisher-approved

#### Scenario: Trusted pinned release
- **WHEN** the owned package passes native trust, application identity and the independently pinned publisher policy
- **THEN** the returned publisher-verified owner retains the same private application tree and structural summary

### Requirement: Bound verification and preserve ownership limits
Verification SHALL observe cancellation, elapsed-time bounds and signed release freshness before and after native operations. Child processes SHALL be owned, bounded in output and terminated/reaped on timeout, cancellation or failure; backend text and paths SHALL NOT escape fixed error categories. Failure or unwind SHALL clean the consumed private package after verification handles close. Native platform checks MAY perform OS trust/revocation network requests, but verification SHALL NOT contact Jenkins, prompt for trust, modify trust stores, install, launch or replace the app. Success SHALL be documented as point-in-time evidence, not immutable storage or a future installation guarantee.

#### Scenario: Native check stalls or emits excessive output
- **WHEN** a native verification process exceeds its budget, cancellation is requested or output exceeds its bound
- **THEN** verification returns no approved owner and reaps the child before private cleanup

#### Scenario: Release expires during verification
- **WHEN** signed release validity ends before the final verification check
- **THEN** no publisher-verified owner is returned even after successful platform checks
