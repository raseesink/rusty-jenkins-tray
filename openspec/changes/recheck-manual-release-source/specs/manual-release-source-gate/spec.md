## MODIFIED Requirements

### Requirement: Verify the release source against its exact version tag

Before packaging, the platform scripts SHALL record the clean checkout's HEAD and require that both the local and origin tags named for the Cargo package version resolve to that commit. Other tags on the same commit SHALL be irrelevant. Before each release write, including draft creation, upload and publication, the scripts SHALL recheck cleanliness, HEAD and both exact version refs against the original commit. A failed check SHALL cause a readable refusal and prevent further release writes. Any already created local output, draft or attachment SHALL be retained.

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
