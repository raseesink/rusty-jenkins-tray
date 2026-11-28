# Signed release metadata Specification

## Purpose

Authenticate and validate bounded Rust release metadata before any update can be offered for a supported desktop platform.

## Requirements

### Requirement: Authenticate exact bounded release bytes
The verifier SHALL accept at most 65536 manifest bytes and a detached 64-byte Ed25519 signature, verified strictly over the ASCII prefix `RustyJenkinsTray release manifest v1` followed by LF and the exact manifest bytes. Trust SHALL come only from a caller-supplied 32-byte out-of-band public key, never a key from metadata. Invalid keys, signatures, modified bytes or oversized input SHALL fail before metadata is used.

#### Scenario: Modified signed manifest
- **WHEN** any manifest byte changes without a corresponding trusted signature
- **THEN** verification fails and exposes no offered release

### Requirement: Validate stable release identity and freshness
Authenticated JSON SHALL use schema 1, application ID `org.rustyjenkinstray.app`, channel `stable`, a stable three-component SemVer version without prerelease/build metadata, and unsigned publication/expiry Unix seconds. Unknown or duplicate fields, invalid JSON and unsupported values SHALL fail. Publication SHALL be no later than the caller's current time; expiry SHALL be strictly later than current time and publication, with a maximum validity period of seven days. The verifier SHALL perform no filesystem, clock or network access.

#### Scenario: Expired or future metadata
- **WHEN** a correctly signed manifest is expired, published in the future or valid for more than seven days
- **THEN** it fails explicitly rather than reporting that the application is up to date

### Requirement: Validate every declared artifact
Metadata SHALL contain one to sixteen artifacts with unique supported target triples: aarch64-apple-darwin, x86_64-apple-darwin and x86_64-pc-windows-msvc. Each artifact SHALL declare a compatible format (macos-app-zip or windows-portable-zip), an absolute HTTPS URL without credentials, query or fragment and with only the standard HTTPS port, rejecting whitespace, control characters, backslashes, missing authority and userinfo markers even if empty, a size from one byte through 2147483648 bytes, and exactly 64 lowercase hexadecimal SHA-256 characters. Invalid artifacts SHALL invalidate the entire manifest even when they target another platform. A missing requested target SHALL be an explicit unavailable-artifact error.

#### Scenario: Ambiguous or mismatched artifacts
- **WHEN** a signed manifest repeats a target, mismatches its format or contains an invalid artifact for another target
- **THEN** it fails without selecting a download

### Requirement: Offer only newer compatible verified metadata
After full authentication/validation, the verifier SHALL compare release SemVer precedence against a valid caller-provided installed SemVer version, ignoring installed build metadata. A greater stable release SHALL return immutable metadata binding its version, target, URL, byte size and digest. Equal or lower precedence SHALL return no update. Invalid installed versions SHALL fail explicitly. Returned metadata SHALL NOT imply artifact-byte verification, OS publisher signing or installation. Errors SHALL use fixed categories without echoing payloads, URLs, keys or dependency diagnostics.

#### Scenario: Version precedence and target
- **WHEN** a valid compatible stable 1.10.0 release is compared with installed 1.9.0
- **THEN** it is offered with the requested target's exact validated artifact identity

#### Scenario: No downgrade or build-metadata update
- **WHEN** installed precedence is greater than or equal to the valid compatible release
- **THEN** no update is offered, including when only installed build metadata differs

### Requirement: Produce a manifest from local release archives

An offline release command SHALL take a stable release version, validity interval and one or more supported target, HTTPS URL and local ZIP triples. It SHALL verify ZIP structure, archive version and architecture and calculate the exact downloadable bytes' size and SHA-256. Invalid metadata, repeated targets or mismatched archives SHALL return a fixed error without emitting a manifest. Successful output SHALL be the updater's exact schema-one JSON, ready to sign with the existing prefix. The command SHALL neither use a private signing key nor publish artifacts or metadata.

#### Scenario: Generate and sign metadata for multiple platforms

- **WHEN** a maintainer supplies matching release ZIPs and metadata and signs the exact resulting bytes using the existing detached-signature contract
- **THEN** the existing verifier accepts the manifest and selects the corresponding archive for each requested target

#### Scenario: A package does not match the declared release

- **WHEN** a local ZIP has the wrong version, architecture or structure
- **THEN** the command fails before writing any JSON to stdout

### Requirement: Verify the complete local signed release set

The offline release command SHALL accept an expected stable release version, the exact manifest bytes, a detached raw Ed25519 signature, an independently trusted public key and one local ZIP for each declared target. It SHALL authenticate and validate the metadata using updater rules without applying installed-version comparison, then check exact target-set equality, version, archive bytes and package structure. It SHALL fail on outdated metadata through completion of inspection. It SHALL report failures without echoing paths, key material, URLs or payloads. Verification SHALL perform no network access or publication and SHALL leave all supplied files unchanged.

#### Scenario: Verify the release after signing

- **WHEN** a maintainer supplies fresh signed metadata, the trusted key, and exactly the ZIPs bound by the signed target set and expected version
- **THEN** verification succeeds independently of the maintainer's host platform

#### Scenario: Refuse an incomplete or mismatched release

- **WHEN** an input archive is missing, extra, repeated, structurally invalid or differs from the signed bytes, or the manifest, signature, key, version or validity fails validation
- **THEN** verification fails without claiming success
