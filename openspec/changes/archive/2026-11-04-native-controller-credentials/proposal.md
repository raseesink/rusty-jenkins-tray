## Why

Saved monitoring choices currently have no persistent authentication source. Add native secure credential storage so the polling worker can authenticate Jenkins reads without putting tokens in configuration JSON.

## What Changes

- Store username/API-token pairs in macOS Keychain or Windows Credential Manager, indexed by normalized controller URL under a fixed application service.
- Support save, load, replacement and idempotent deletion with explicit absence, corruption and backend-error behavior.
- Redact credential Debug output, reject invalid Basic-auth inputs, and zeroize owned secret buffers.
- Create authenticated Jenkins clients from the vault; storage errors must never silently downgrade to anonymous access.
- Add deterministic injected-store tests and an explicitly invoked native round-trip smoke test on supported hosts.

## Capabilities

### New Capabilities
- `controller-credentials`: Native credential persistence and authenticated client construction.

### Modified Capabilities

None. Non-secret configuration stays unchanged; credential lifecycle wiring belongs to the application layer.

## Impact

Adds keyring-core, target-specific native providers, and zeroize. No global default credential store and no plaintext fallback. Controller relocation does not implicitly copy credentials to a new endpoint. UI workflows, legacy credential import and polling remain required subsequent work.
