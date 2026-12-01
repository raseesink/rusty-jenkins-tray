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

### Requirement: Verify the macOS app restored from the release ZIP

Before any GitHub release write, the macOS script SHALL extract the locally packaged ZIP into a private temporary location. It SHALL require a top-level `Rusty Jenkins Tray.app` with a valid deep, strict macOS code signature, signing identifier and bundle identifier `org.rustyjenkinstray.app`, executable name `rusty-jenkins-tray`, package type `APPL` and both bundle version fields equal to the numeric Cargo package version. It SHALL require the ZIP's size and SHA-256 to match across verification. A failure SHALL report a readable reason and preserve the local output and draft. The script SHALL remove the temporary extraction after verification.

The app's declared executable SHALL be a regular file with its owner execute permission.

#### Scenario: Release ZIP restores the signed app for the tagged version
- **WHEN** the locally packaged ZIP restores the expected signed app with the expected identity and version and the fingerprint remains stable
- **THEN** the script clears the temporary extraction and continues to the existing release gates with that ZIP fingerprint

#### Scenario: The ZIP cannot be restored or its app fails verification
- **WHEN** the ZIP cannot be extracted, its expected app is absent, its signature fails verification, its bundle identity or version differs, or its main executable is missing or lacks the required mode
- **THEN** the script reports failure, clears the temporary extraction and makes no release writes

#### Scenario: The ZIP changes during verification
- **WHEN** the local ZIP fingerprint changes between the initial and final verification reads
- **THEN** the script reports failure, clears the temporary extraction and makes no release writes
