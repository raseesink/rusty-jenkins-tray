# Manual release asset gate

## Purpose

Ensure a manual tagged release offers exactly one supported macOS ZIP and one Windows x64 ZIP for its Cargo package version.

## Requirements

### Requirement: Validate draft attachments at manual release transitions

The platform scripts SHALL compare asset names case-sensitively for the exact Cargo package version. The macOS names SHALL include either arm64 or x86_64 and the Windows name SHALL specify x64. Before building and immediately before preparing the upload, a command SHALL accept only an absent release or a draft that is empty or holds only the exact other-platform ZIP. After its upload, a command SHALL publish only if the draft contains exactly its own asset and one valid other-platform asset, both reported as uploaded. A draft with only the uploaded own asset SHALL remain a draft. Malformed release data, unexpected contents or an already-published release SHALL cause a readable failure without further release writes.

#### Scenario: Matching downloads in either upload order
- **WHEN** the second platform attaches its own ZIP to a draft already containing the other platform ZIP for that version
- **THEN** the script observes both exact assets and publishes the draft

#### Scenario: Stale or unexpected attachment
- **WHEN** the queried release has an asset for a different version, an unexpected name or extension, a duplicate, or two macOS architecture ZIPs
- **THEN** the command fails without additional release writes

#### Scenario: Draft changes during packaging
- **WHEN** a draft acquires an unexpected asset or becomes public while a platform packages its own ZIP
- **THEN** the command reports the conflict and does not upload

#### Scenario: Incomplete upload placeholder
- **WHEN** an expected asset name appears with an asset state other than uploaded
- **THEN** the command reports an incomplete upload and makes no further release writes
