## ADDED Requirements

### Requirement: Produce a manifest from local release archives

An offline release command SHALL take a stable release version, validity interval and one or more supported target, HTTPS URL and local ZIP triples. It SHALL verify ZIP structure, archive version and architecture and calculate the exact downloadable bytes' size and SHA-256. Invalid metadata, repeated targets or mismatched archives SHALL return a fixed error without emitting a manifest. Successful output SHALL be the updater's exact schema-one JSON, ready to sign with the existing prefix. The command SHALL neither use a private signing key nor publish artifacts or metadata.

#### Scenario: Generate and sign metadata for multiple platforms

- **WHEN** a maintainer supplies matching release ZIPs and metadata and signs the exact resulting bytes using the existing detached-signature contract
- **THEN** the existing verifier accepts the manifest and selects the corresponding archive for each requested target

#### Scenario: A package does not match the declared release

- **WHEN** a local ZIP has the wrong version, architecture or structure
- **THEN** the command fails before writing any JSON to stdout
