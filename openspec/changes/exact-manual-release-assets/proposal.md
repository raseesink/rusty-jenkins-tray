## Why

Both manual release commands use prefix matches to decide when to publish. A stale, misnamed, or unrelated attachment can make the draft appear ready before it has the two downloads promised by the release procedure.

## What Changes

- Validate draft assets against the tagged Cargo version and supported platform names.
- Recheck the draft after the build and before uploading, then publish only after observing precisely the two expected downloads.
- Report unexpected draft contents so the operator can correct the draft.

## Capabilities

### New Capabilities

- `manual-release-asset-gate`: Exact asset checks for the macOS and Windows manual release commands.

### Modified Capabilities

## Impact

Changes both release scripts and the release guide. Uses local fixture tests for release decisions and leaves actual first-release acceptance in the existing manual release change.
