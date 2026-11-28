## Why

Update checks consume signed release metadata, but release tooling currently leaves maintainers to assemble the manifest and calculate archive digests by hand.

## What Changes

- Add an offline command that builds the updater's manifest from local release ZIPs and their HTTPS URLs.
- Verify archive structure, version and architecture before emitting the JSON bytes for detached signing.
- Document how the output fits the existing signing contract.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `signed-release-metadata` gains an offline producer.

## Impact

Adds a Rust release command and reuses the existing metadata and package validation. Private signing keys, feed publication and release signing remain external inputs.
