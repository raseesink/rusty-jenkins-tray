## Why

The project has macOS development bundles but no distributable Windows artifact. Add a portable Windows development ZIP and a CI path that tests the extracted executable before uploading it.

## What Changes

- Add a Rust packaging command for a structurally validated x64 Windows PE executable and unused ZIP destination.
- Include only the executable, version/identity/SHA-256 manifest and portable-use instructions under a fixed product directory, with no settings or credentials.
- Stage beside the destination and publish without replacing existing files; redact errors and clean failures.
- Configure Windows CI to build a release executable with static CRT, package it, extract it, compare its bytes/hash, run fixture-only native smoke and upload only after success.
- Document local packaging, extraction, runtime prerequisites and the distinction between configured CI and observed Windows execution.

## Capabilities

### New Capabilities

- `windows-portable-package`: Validated, non-replacing Windows development ZIP and extracted-artifact CI verification.

### Modified Capabilities

None. Existing native smoke, settings and credentials contracts remain authoritative.

## Impact

New packaging module/CLI/tests, PE parsing using the existing goblin dependency, a minimal ZIP dependency and Windows workflow/docs. Windows x64 is the initial packaged architecture. This technical step does not finish Windows installer/signing, native notification presentation or all runtime parity. No Windows host or Git remote is connected here; record that limitation rather than treating fixtures or CI YAML as runtime proof.
