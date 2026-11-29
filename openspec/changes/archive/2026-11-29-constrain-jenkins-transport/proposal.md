## Why

The original app exposes an option for Jenkins controllers with privately issued certificates. Rusty Jenkins Tray already relies on normal TLS verification, and its client API documents support for additional trust roots. That API accepts a whole reqwest builder, which can replace the TLS backend and change behavior beyond roots and proxies. The client needs a boundary suitable for future controller-specific trust settings.

## What Changes

- Replace the raw builder input with typed additional trust roots and proxy selection.
- Verify additional-root success and certificate rejection with a disposable TLS Jenkins fixture.
- Preserve default system trust and proxy behavior, credential scoping, redirect refusal and one-shot actions.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `jenkins-read`: Limit transport customization to trusted roots and proxy routing.

## Impact

Jenkins client construction, local integration fixtures, and the client API documentation. Desktop callers continue to use the standard client constructor and platform trust.
