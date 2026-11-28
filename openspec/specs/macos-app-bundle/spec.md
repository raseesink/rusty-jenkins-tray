# macOS app bundle

## Purpose

Provide a development macOS app bundle with a stable application identity and verified native runtime as a prerequisite for modern notification delivery.

## Requirements

### Requirement: Build a recognizable development app bundle
The packaging command SHALL accept an existing supported macOS executable and an output .app path, produce Contents/MacOS/rusty-jenkins-tray and valid Info.plist metadata, and retain executable permissions. Metadata SHALL identify org.rustyjenkinstray.app, the product name and a numeric version derived from the Cargo package version. Invalid input, paths or metadata/tool failures SHALL return readable redacted errors.

#### Scenario: Package a built executable
- **WHEN** the command receives a valid built executable and unused .app destination
- **THEN** the produced bundle contains that executable and the declared application identity/version

### Requirement: Stage sign and publish without replacement
The command SHALL stage in a private directory beside the destination, validate metadata, apply an ad-hoc signature and verify it before publication. Existing destinations, including a destination created during signing, SHALL NOT be overwritten. Failed staging/signing/publication SHALL NOT leave a partial destination or abandoned staging directory. Existing destination contents SHALL remain intact.

#### Scenario: Destination appears during signing
- **WHEN** another writer creates the destination before publication
- **THEN** publication fails without replacing that destination

### Requirement: Verify the signed native runtime
The project SHALL provide an explicit macOS smoke test that packages the actual app, verifies its published signature and runs its native window/tray smoke while requiring runtime bundle identifier org.rustyjenkinstray.app. The test SHALL use isolated fixture state, write captures outside the app and exercise clean shutdown. This SHALL NOT be reported as notification delivery, release signing/notarization or Windows runtime proof.

#### Scenario: Bundled fixture startup
- **WHEN** the signed bundle runs with required identity and an absolute smoke output directory from another working directory
- **THEN** runtime identity validation and the native smoke pass without user settings/credentials or bundle mutation

### Requirement: Exercise the Intel macOS build

The project SHALL provide an explicit Intel macOS coverage gate. It SHALL execute tests for the x86_64-apple-darwin target, including the native desktop and signed development bundle smoke, and enforce full production line, function and region coverage. The Intel gate SHALL keep its build and report artifacts separate from the default gate. Evidence collected using Rosetta SHALL identify the translated environment.

#### Scenario: Run the Intel gate on an Apple silicon Mac

- **WHEN** the Intel gate is run with the pinned Rust target and Rosetta available
- **THEN** it executes the x86_64 tests and native smoke fixtures and writes separate Intel coverage reports
