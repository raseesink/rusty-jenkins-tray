# Windows portable package Specification

## Purpose

Provide a reproducible Windows development download with a known executable identity and an explicit gate for exercising the extracted native application.

## Requirements

### Requirement: Package an identified Windows executable
The packaging command SHALL accept a regular x64 Windows PE32+ executable image and unused .zip destination. It SHALL reject malformed/truncated headers, unsupported architecture, DLLs, unsupported subsystems and images without a file-backed executable entry point. The ZIP SHALL contain only a fixed product directory with the unchanged executable, a manifest declaring product identity, Cargo version, architecture and executable SHA-256, and portable-use instructions. It SHALL NOT collect adjacent files, user settings or credentials. Successful identical inputs SHALL produce identical archive bytes.

#### Scenario: Package an executable beside sensitive files
- **WHEN** the input directory also contains settings, credentials or unrelated files
- **THEN** the archive contains only its three declared product files and its executable hash matches the supplied bytes

#### Scenario: Invalid executable
- **WHEN** the input is a truncated, incompatible or non-executable PE image
- **THEN** packaging fails explicitly without creating an archive destination

### Requirement: Publish a complete archive without replacement
The command SHALL stage a complete archive beside the destination and publish only after finalization and file synchronization. Existing files, directories or symlinks at the destination, including those created before publication, SHALL remain unchanged. Failure SHALL clean staging and return a readable redacted error without leaving a partial archive. CLI help SHALL succeed and invalid arguments or failures SHALL exit unsuccessfully.

#### Scenario: Destination appears during staging
- **WHEN** a competing writer creates the destination before publication
- **THEN** publication fails and preserves that writer's contents

### Requirement: Gate Windows artifact upload on extracted smoke
Windows CI SHALL be configured to build the actual release x64 app with static CRT, package it, extract the ZIP in an isolated directory, compare extracted executable bytes against the built input and its manifest digest, and run fixture-only native window/tray smoke from an unrelated directory with a timeout. It SHALL upload the package only after successful verification and retain smoke captures for diagnosis. Documentation SHALL distinguish configured CI from observed Windows execution and explain extraction/startup, standard settings location, unsigned development status and remaining installer/signing/runtime validation.

#### Scenario: Extracted app fails its smoke
- **WHEN** the Windows smoke times out, exits unsuccessfully or fails byte/digest verification
- **THEN** the workflow fails before uploading the portable package

### Requirement: Document current Windows startup requirements

The README inside the portable ZIP and the packaging guide SHALL identify compatibility with a native graphics adapter supported by Wgpu and describe the static C runtime used in local Windows release builds. The packaged README SHALL describe the extract-and-run workflow and unsigned development status.

#### Scenario: A user extracts the development ZIP

- **WHEN** the user checks the bundled README for startup prerequisites
- **THEN** it describes the Wgpu graphics requirement and the local static-runtime build
