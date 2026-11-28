## Why

The offline manifest producer prepares metadata for detached signing. Release maintainers need to confirm that the bytes returned by signing cover the complete intended set of local ZIPs before publishing a feed.

## What Changes

- Add an offline verification mode that takes the release version, exact signed manifest files, a trusted public key and the complete local ZIP set.
- Reuse updater authentication and package inspection and document how to use the verification result.

## Capabilities

### Modified Capabilities

- `signed-release-metadata` gains offline verification of a signed manifest against the full local release set.

## Impact

The release manifest CLI, shared release metadata validation, release documentation and release acceptance tests.
