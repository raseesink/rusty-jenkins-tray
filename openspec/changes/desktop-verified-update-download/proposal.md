## Why

The desktop can authenticate a new release but cannot yet deliver its archive. The existing bounded HTTPS transport and verified staging engine need an explicit user action and owned background lifecycle so users can save updates without freezing monitoring or accepting incomplete bytes.

## What Changes

- Add an explicit About action to download an offered authenticated release to a user-entered absolute unused .zip path.
- Capture release version and destination in one owned background transfer, independent of later metadata checks or edits.
- Present pending, cooperative cancellation, saved and fixed failure feedback; preserve existing files and keep monitoring/navigation responsive.
- Cancel/join accepted work on Quit and Drop, with truthful publication/cancellation-race limits.
- Verify actual loopback HTTPS publication, worker failures and widget/lifecycle behavior under the full coverage/native gate.

## Capabilities

### New Capabilities

- `desktop-update-download`: explicit verified archive saving and its desktop/background lifecycle.

### Modified Capabilities

None. Checking alone continues to perform no download or installation.

## Impact

Release download worker, immutable authenticated release copying, update-service offer access, About controls and Desktop shutdown. Reuses current transport/staging and dependencies. Public feed/key provisioning, ZIP/OS signature verification, extraction, installation and distribution signing remain separate work.
