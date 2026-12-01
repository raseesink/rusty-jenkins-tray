# Manual release asset gate

## Purpose

Ensure a manual tagged release offers exactly one supported macOS ZIP and one Windows x64 ZIP for its Cargo package version.

## Requirements

### Requirement: Validate draft attachments at manual release transitions

The platform scripts SHALL compare asset names case-sensitively for the exact Cargo package version. The macOS names SHALL include either arm64 or x86_64 and the Windows name SHALL specify x64. Before building and immediately before preparing the upload, a command SHALL accept only an absent release or a draft that is empty or holds only the exact other-platform ZIP. Before any release write, the script SHALL record the packaged ZIP's byte size and SHA-256 digest. After its upload, the script SHALL require the exact own-platform asset to report the recorded size and digest before announcing a successful attachment or publishing. A command SHALL publish only if the draft contains exactly that verified asset and one valid other-platform asset, both reported as uploaded. A draft with only the verified own asset SHALL remain a draft. Malformed release data, missing or mismatched own-asset fingerprint fields, unexpected contents or an already-published release SHALL cause a readable failure without further release writes. A failed fingerprint check SHALL preserve existing local output and draft attachments.

#### Scenario: Matching downloads in either upload order
- **WHEN** the second platform attaches its own ZIP to a draft already containing the other platform ZIP for that version
- **THEN** the script observes both exact assets, verifies its own uploaded ZIP's size and digest and publishes the draft

#### Scenario: Stale or unexpected attachment
- **WHEN** the queried release has an asset for a different version, an unexpected name or extension, a duplicate, or two macOS architecture ZIPs
- **THEN** the command fails without additional release writes

#### Scenario: Draft changes during packaging
- **WHEN** a draft acquires an unexpected asset or becomes public while a platform packages its own ZIP
- **THEN** the command reports the conflict and does not upload

#### Scenario: Incomplete upload placeholder
- **WHEN** an expected asset name appears with an asset state other than uploaded
- **THEN** the command reports an incomplete upload and makes no further release writes

#### Scenario: Own attachment has an unverifiable fingerprint
- **WHEN** the draft reports the own-platform ZIP as uploaded but its size or SHA-256 is missing, malformed or differs from the pre-upload fingerprint
- **THEN** the script reports failure, preserves the ZIP and draft attachments and makes no further release writes

#### Scenario: Upload succeeds with only the verified own attachment
- **WHEN** the post-upload draft contains only the uploaded own-platform asset with the recorded byte size and SHA-256
- **THEN** the script reports a successful attachment and leaves the release as a draft
