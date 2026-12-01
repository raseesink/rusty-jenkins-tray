## ADDED Requirements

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
