## Why

Downloaded archive integrity is now established, but safe update preparation still needs package identity and structure checks. Signed bytes alone do not prove the archive contains the expected app, version or architecture, or that its paths and expanded contents are suitable for later extraction.

## What Changes

- Add an offline inspector for both supported package formats using authenticated release metadata and a private revalidated archive snapshot.
- Reject unsafe/ambiguous ZIP entries, duplicate/colliding names, links/special entries, header inconsistencies, corrupt data and excessive entry/expanded-size bounds.
- Validate Windows exact portable contents, manifest identity/version/digest and x64 executable; validate the macOS app root, XML scalar Info.plist identity/version and target-compatible executable.
- Reuse current structural executable validators and exercise a real locally packaged macOS app ZIP, while preserving explicit OS-signature/installation limits.

## Capabilities

### New Capabilities

- `release-package-inspection`: bounded authenticated archive structure and platform identity inspection before update preparation.

### Modified Capabilities

None. Downloads continue to establish byte publication only.

## Impact

Portable release inspector, shared executable validation and XML parser dependency already present transitively. This is the package-validation technical step toward installation; no extraction, installation, public publisher, OS signing approval or new desktop action is claimed.
