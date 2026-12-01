## Context

The release command creates its ZIP with `ditto`. The native desktop smoke
already restores an app with `ditto` and verifies it with deep, strict
`codesign` checks.

## Goals / Non-Goals

Use the native macOS tools and Python 3 available to the release command.
Keep this gate within the existing ad-hoc development-signature model.

## Decisions

- Extract with `ditto` into a private temporary directory so the check sees
  the same executable modes and macOS metadata a download restores. Remove
  the temporary extraction on success and failure.
- Ask `codesign` to validate the signature and match the signing identifier
  and its sealed Info.plist fields. Use the numeric part of the Cargo
  version for both bundle version fields, as the Rust bundler does.
- Check that the restored main executable is a regular file with its owner
  execute permission. Native signature validation can succeed even when a
  ZIP loses that permission.
- Fingerprint the ZIP before and after the extraction check. Return the
  matching fingerprint to the release script for its existing uploaded asset
  comparison. A fingerprint change before the check completes aborts the
  release.

## Risks / Trade-offs

The verification uses temporary disk space and two sequential reads of the
local ZIP. Keeping the post-upload fingerprint comparison detects any
subsequent change to the uploaded bytes.
