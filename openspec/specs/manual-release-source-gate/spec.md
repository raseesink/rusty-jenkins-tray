# Manual release source gate

## Purpose

Ensure both manual release scripts build the same clean, version-tagged source commit before opening or updating a draft release.

## Requirements

### Requirement: Verify the release source against its exact version tag

Before packaging, the scripts SHALL record the clean checkout's HEAD and verify that the exact tag for the Cargo package version resolves to that commit locally and on origin. Before packaging, the scripts SHALL resolve the effective fetch URL for `origin` to a supported GitHub.com repository. All release reads and writes SHALL explicitly use that repository, even when GitHub CLI defaults or a separate Git push URL identify another repository. Each source check SHALL verify that the effective fetch URL remains the one recorded at startup. Other tags SHALL be irrelevant. Before creating a draft, uploading or publishing, each script SHALL recheck cleanliness, HEAD and both exact version refs against the original commit. A failed check SHALL report the problem, stop further release writes and retain any completed local output, draft or attachment.

#### Scenario: Several tags identify HEAD
- **WHEN** a clean HEAD carries the expected version tag and an additional marker tag
- **THEN** both scripts use the exact version tag to check eligibility

#### Scenario: Git status cannot determine cleanliness
- **WHEN** the status command fails or reports tracked or untracked changes
- **THEN** both scripts refuse packaging and make no release write

#### Scenario: Origin tag cannot be verified
- **WHEN** the origin query fails, the version tag is missing, or it resolves to another commit before packaging
- **THEN** both scripts report the source verification failure before packaging

#### Scenario: Source changes during packaging
- **WHEN** packaging leaves a dirty or unverifiable checkout, moves HEAD or changes either version tag
- **THEN** the script keeps its completed local output and refuses to create a draft or upload an asset

#### Scenario: Changed HEAD and tags agree on a new commit
- **WHEN** HEAD and both version tags all move to a new commit during the run
- **THEN** the script reports the changed HEAD and performs no further release writes

#### Scenario: Source changes after draft creation
- **WHEN** draft creation succeeds and the source check before upload fails
- **THEN** the script leaves the empty draft and refuses to upload

#### Scenario: Source changes after upload
- **WHEN** the ZIP is uploaded to an otherwise publishable draft and the source check before publication fails
- **THEN** the draft retains both attachments and remains unpublished

#### Scenario: GitHub CLI and Git push target another repository
- **WHEN** a supported GitHub.com fetch URL contains the verified tag and GitHub CLI defaults or the push URL identify another repository
- **THEN** the script uses the fetch URL's GitHub.com repository for every release read, creation, upload and publication

#### Scenario: The origin fetch destination cannot be determined
- **WHEN** the effective fetch URL is missing, malformed or unsupported
- **THEN** the script reports the configuration error before packaging or reading or writing a release

#### Scenario: The origin fetch URL changes
- **WHEN** the script observes a different effective fetch URL before or during a later tag query
- **THEN** it reports the change, keeps completed output or attachments and refuses further release writes even if the new repository's tag matches HEAD
