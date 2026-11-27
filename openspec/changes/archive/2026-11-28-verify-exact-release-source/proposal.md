## Why

Both manual release scripts can reject a valid version commit when another tag on the same commit wins Git's tag selection. They also need to distinguish a clean worktree from a failed Git status command.

## What Changes

Require successful Git checks for a clean tree and the exact local and remote version ref before either script begins packaging.

## Capabilities

### New Capabilities

- `manual-release-source-gate`: Verify the source commit for a manually built release.

### Modified Capabilities

## Impact

The Bash and PowerShell release preflight checks change. The existing extraction and upload gates still run for accepted releases.
