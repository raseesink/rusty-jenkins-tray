# Manual release source gate

## Purpose

Ensure both manual release scripts build the same clean, version-tagged source commit before opening or updating a draft release.

## Requirements

### Requirement: Verify the release source against its exact version tag

Before packaging, the platform scripts SHALL successfully verify a clean worktree and require that both the local and origin tags named for the Cargo package version resolve to HEAD. Other tags on the same commit SHALL be irrelevant. Missing or mismatched refs and failed Git checks SHALL result in a readable refusal before packaging or any release write.

#### Scenario: Several tags identify HEAD
- **WHEN** a clean HEAD carries the expected version tag and an additional marker tag
- **THEN** both scripts use the exact version tag to check eligibility

#### Scenario: Git status cannot determine cleanliness
- **WHEN** the status command fails or reports tracked or untracked changes
- **THEN** both scripts refuse packaging and make no release write

#### Scenario: Origin tag cannot be verified
- **WHEN** the origin query fails, the version tag is missing, or it resolves to another commit
- **THEN** both scripts report the source verification failure before packaging
