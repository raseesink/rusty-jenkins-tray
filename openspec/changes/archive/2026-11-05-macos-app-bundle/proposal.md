## Why

Modern macOS notifications require a real app bundle and signing identity, while the current app runs only as a loose Cargo executable. A verified development bundle is the next native-alert prerequisite and a concrete packaging deliverable.

## What Changes

- Add a Rust packaging command for an already-built macOS executable, producing a standard .app layout with stable identifier org.rustyjenkinstray.app and Cargo-derived version metadata.
- Stage privately, validate metadata, ad-hoc sign and verify before publishing; refuse existing destinations, including publication races, and clean failed staging.
- Add a runtime bundle-identity check and explicit smoke-output directory, so bundled smoke works independently of the repository working directory without writing into the app.
- Verify the actual signed bundle with the existing native window/tray lifecycle smoke, and upload a development bundle artifact from macOS CI.
- Preserve ordinary Cargo startup, macOS/Windows quality checks and full shipping Rust coverage. This is a development bundle, not Developer ID signing/notarization, a Windows installer, or proof of alert delivery.

## Capabilities

### New Capabilities
- `macos-app-bundle`: reproducible staged development bundle, non-overwriting publication and signed runtime verification.

### Modified Capabilities
- `desktop-tray-shell`: smoke output can use an explicit directory and optionally require the expected runtime app identity.

## Impact

Adds a packaging library/CLI and native bundle smoke; extends launch options and CI artifacts. Uses tempfile for staging, rustix's macOS exclusive rename, and safe Foundation bundle access. No settings-schema, credential-identity or monitoring-policy changes. Custom application artwork, release signing/notarization and Windows installer identity remain delivery work.
