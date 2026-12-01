## Why

The manual release scripts currently accept an uploaded ZIP based on its name and state. A draft can therefore pass the attachment gate even when GitHub holds different bytes from the ZIP the script prepared.

## What Changes

- Capture the local ZIP's byte size and SHA-256 before release writes.
- Verify the exact own-platform attachment against that fingerprint before reporting a successful draft attachment or publishing.
- Stop on missing, invalid or mismatched metadata and preserve existing local output and draft attachments for inspection.

## Capabilities

### New Capabilities

### Modified Capabilities

- `manual-release-asset-gate` requires matching upload fingerprints from both platform scripts.

## Impact

Both manual release scripts, their dual-platform fixture suite and the operator guide.
