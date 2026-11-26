## Purpose

Publish occasional hand-downloadable macOS and Windows builds as one GitHub Release from a single tagged commit, built locally and started manually, without hosted runners.

## ADDED Requirements

### Requirement: No hosted automation on ordinary development events
The repository SHALL NOT configure any GitHub Actions workflow triggered by push, pull request, schedule or other automatic events. Any remaining workflow SHALL be `workflow_dispatch` only and SHALL NOT be part of the release procedure.

#### Scenario: Pushing a commit
- **WHEN** a commit is pushed to any branch or a pull request is opened
- **THEN** no GitHub Actions run starts

### Requirement: Release only from the tagged version commit
Each platform release command SHALL be started manually and SHALL refuse to build or upload unless the working tree is clean, `HEAD` is exactly the commit of tag `v<version>` where `<version>` is the Cargo package version, and that tag exists on the remote. Refusal SHALL exit unsuccessfully with a readable reason and SHALL NOT create or change any release.

#### Scenario: Version and tag disagree
- **WHEN** the Cargo version is 0.2.0 but `HEAD` is tagged `v0.1.9` or untagged
- **THEN** the command exits unsuccessfully before building and no release is created or changed

#### Scenario: Uncommitted changes
- **WHEN** the working tree has modified or untracked tracked-path files
- **THEN** the command exits unsuccessfully before building

### Requirement: Build release downloads without running test suites
The macOS command SHALL build the release executable, produce the ad-hoc signed development app bundle for the building Mac's architecture and a zip named `RustyJenkinsTray-macos-<arch>-<version>.zip` (for example `arm64`). The Windows command SHALL build the static-CRT x64 MSVC release executable and package `RustyJenkinsTray-windows-x64-<version>.zip`. Neither command SHALL run formatting, Clippy, unit/integration test suites or coverage.

#### Scenario: Successful macOS build
- **WHEN** the macOS command runs on a clean tagged checkout
- **THEN** it produces the versioned macOS zip containing the app bundle and runs no test suite

### Requirement: Assemble one draft release before publishing
Each platform command SHALL create a draft GitHub Release for the tag if none exists, then attach its own zip. The release SHALL be published (made non-draft) by whichever command, after its upload, finds both platform zips attached; until then it SHALL remain a draft. A command SHALL NOT replace an already-attached asset of the same name and SHALL NOT change an already-published release.

#### Scenario: Second platform completes the release
- **WHEN** the draft already holds one platform zip and the other command attaches its verified zip
- **THEN** the release is published containing exactly both platform zips

#### Scenario: Only one platform uploaded
- **WHEN** only one platform zip has been attached
- **THEN** the release remains a draft and is not visible as a published release

#### Scenario: Asset already attached
- **WHEN** a command finds its own platform zip already attached to the draft
- **THEN** it exits unsuccessfully without replacing that asset

#### Scenario: Release already published
- **WHEN** a command targets a tag whose release is already published
- **THEN** it exits unsuccessfully before building and without changing that release
