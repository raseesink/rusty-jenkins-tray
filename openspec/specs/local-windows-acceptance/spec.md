# Local Windows acceptance

## Purpose

Run an isolated Windows desktop acceptance suite for one source revision and retain its results without publishing a release.

## Requirements

### Requirement: Run Windows acceptance without publishing

The local PowerShell entry point SHALL require an interactive Windows session, a clean Git worktree and a fresh evidence directory. It SHALL run formatting, strict Clippy and all-target, all-feature instrumented tests for Windows x64 MSVC. It SHALL execute the desktop, credential and silent WAV fixtures and require 100% production line, function and region coverage. It SHALL then build the static CRT release, create the portable ZIP, and apply the existing extracted-package verifier. It SHALL make no Git pushes or release changes.

#### Scenario: Successful local run
- **WHEN** every stage succeeds on Windows and the source revision remains clean and unchanged
- **THEN** the command succeeds with a verified development package, logs and coverage reports for that commit

#### Scenario: Native or coverage failure
- **WHEN** a mandatory test or threshold fails
- **THEN** the command fails, retains evidence produced so far, and does not proceed to package verification

### Requirement: Bind evidence to the tested revision

Evidence SHALL identify the start commit and platform target, record each completed stage, and indicate success only after the final source check and extracted-package verification pass. A command SHALL preserve existing evidence directories and restore its caller's directory and process settings. The command SHALL keep positive publisher signature, manual toast clicks and real Jenkins acceptance independent of its automated result.

#### Scenario: Source changes during a run
- **WHEN** HEAD or worktree cleanliness changes before the final source check
- **THEN** the command fails and leaves a record of its original commit and completed stages
