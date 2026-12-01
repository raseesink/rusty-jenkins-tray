## Why

The macOS release script checks the app before creating the ZIP. A damaged
archive or a correctly signed app with the wrong identity can still reach a
GitHub draft.

## What Changes

- Extract the local macOS ZIP to a temporary directory and verify the restored
  app's signature, bundle identity and version before any release write.
- Preserve the local ZIP and any existing draft assets when verification fails.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `manual-release-asset-gate` adds native verification of the local macOS ZIP.

## Impact

The macOS release script uses the existing system extraction and signing tools.
The manual-release fixture and maintainer instructions cover the new check.
