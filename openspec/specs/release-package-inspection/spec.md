# Release package inspection Specification

## Purpose

Establish bounded archive structure and platform identity evidence for authenticated release packages before any update extraction or installation.

## Requirements

### Requirement: Inspect a private authenticated snapshot
Inspection SHALL require authenticated release metadata, a caller-supplied archive reader, cancellation token and current-time callback. It SHALL copy at most signed size plus one probe byte into private temporary storage while requiring exact signed size/SHA-256 and valid metadata through completion. Parsing SHALL operate only on those private verified bytes, never a later reopening of the caller's source. Failure or completion SHALL clean private temporary state. Errors SHALL be fixed categories without paths, archive names, input data or backend text. Inspection SHALL not extract, execute, install, contact servers or modify the source.

#### Scenario: Source has changed since download
- **WHEN** supplied bytes differ from the authenticated archive
- **THEN** inspection fails before interpreting them as a package

#### Scenario: Cancellation or expiry
- **WHEN** cancellation or signed expiry is observed during copying or entry processing
- **THEN** inspection stops and returns no successful package summary

### Requirement: Bound and disambiguate archive entries
The supported package contract SHALL use single-disk ordinary ZIP with at most 4096 entries, a central directory at most 4 MiB, at most 1 GiB expanded bytes, at most 256 MiB per executable and at most 64 KiB per identity document. It SHALL reject unsupported ZIP64/multipart forms, encrypted or non-stored/non-deflated entries, CRC/header inconsistencies, duplicate/case-colliding entries, file/parent conflicts, links and special files. Names SHALL use unambiguous ASCII relative slash paths without traversal, controls, backslashes, colons, empty components, trailing spaces/dots or Windows device components. Entry bodies SHALL be consumed under declared/actual size limits and control checks before success.

#### Scenario: Ambiguous extraction path
- **WHEN** an archive contains traversal, a link, duplicate/case-alias names or a file used as another entry's parent
- **THEN** inspection rejects the whole package without extracting anything

#### Scenario: Excessive or corrupt archive
- **WHEN** declared or actual expanded data exceeds a limit, headers disagree or a body CRC fails
- **THEN** no successful inspection summary is returned

### Requirement: Match package identity to the signed release
Windows packages SHALL contain only the fixed portable root, executable, manifest and README, with manifest product/application/architecture/executable/version and executable SHA-256 matching the actual x64 PE and signed release. macOS packages SHALL contain the fixed app root with the expected executable and XML scalar Info.plist; required app identifier/executable/package type and both versions SHALL match the signed release, and a structurally valid arm64/x64 Mach-O or universal image SHALL include its requested target architecture with executable permissions. Normal app resources/signature files and path-validated ditto AppleDouble metadata MAY be present. Binary/nested plist formats SHALL remain unsupported by this package contract. Structural success SHALL NOT claim OS publisher trust, notarization, arbitrary external package compatibility or permission to install bytes reopened later.

#### Scenario: Wrong version or architecture
- **WHEN** package metadata or executable architecture differs from the signed release
- **THEN** inspection fails explicitly even though the archive's signed digest is correct

#### Scenario: Actual generated macOS app
- **WHEN** the locally generated app bundle is archived with ditto and inspected against synthetic signed metadata
- **THEN** its actual layout passes on macOS without claiming public signing or Windows runtime execution

#### Scenario: Misleading metadata or universal headers
- **WHEN** a macOS package uses a lookalike AppleDouble app root, an incorrect or trailing plist document, or a universal CPU header inconsistent with its embedded image
- **THEN** inspection rejects the package rather than reporting the requested application or architecture
