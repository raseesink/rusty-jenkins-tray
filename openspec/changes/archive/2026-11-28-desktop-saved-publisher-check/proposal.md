## Why

About can verify the bytes and structure of a saved update. It cannot currently tell the user whether the checked package meets the application's independently configured operating-system publisher policy.

## What Changes

- Offer an explicit publisher check for the saved update when trusted build configuration supplies the platform pin.
- Reopen and verify the captured ZIP on the existing archive worker. Report a point-in-time verdict and clean up private files before reporting results.
- Keep the structure check available separately and retain the active platform acceptance requirements.

## Capabilities

### Modified Capabilities

- `desktop-update-download` gains an explicit OS publisher check for the captured archive.

## Impact

About, the archive worker, build-time configuration and desktop/native tests.
