## Why

The source checks verify the version tag on Git's `origin`, while the release commands let GitHub CLI select a repository. A different CLI default or `GH_REPO` can send a release for a verified commit to another repository.

## What Changes

- Derive an explicit GitHub release repository from the effective fetch URL for `origin`.
- Use that repository for all release reads and writes, and stop if `origin` changes during source verification.
- Document the supported GitHub.com remote forms and how separate push URLs affect the tag prerequisite.

## Capabilities

### New Capabilities

### Modified Capabilities

- `manual-release-source-gate` binds source verification to the repository used by the GitHub release commands.

## Impact

Both manual release scripts, their shared fixture suite and the operator guide.
