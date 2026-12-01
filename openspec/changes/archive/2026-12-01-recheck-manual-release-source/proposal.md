## Why

The manual release scripts validate source before packaging. A concurrent modification to the worktree or version tag can invalidate that source while a build, package verifier or GitHub CLI call is running.

## What Changes

- Recheck the clean worktree, original HEAD and exact local and origin version tags at each release-write transition.
- Stop with a readable source failure and retain any draft, uploaded asset or local ZIP already produced.

## Capabilities

### New Capabilities

### Modified Capabilities

- `manual-release-source-gate` extends the exact-tag source verification to draft creation, upload and publication.

## Impact

Both manual release scripts, their shared fixture suite and the operator guide.
