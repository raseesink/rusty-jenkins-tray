## Why

Some Jenkins installations use a private certificate authority. The original app supported these installations through a server option that bypassed validation. The Rust transport can now add an explicit trust root and continue checking the certificate chain and hostname. Users need a way to apply that support to their saved desktop controllers.

## What Changes

- Let users add, review, replace, or remove a public CA certificate for a saved HTTPS controller.
- Use the committed controller trust in polling, project discovery, and build actions.
- Bind the additional certificate to the saved controller address and keep older settings and imports on platform trust by default.

## Capabilities

### New Capabilities

- `controller-certificate-trust`: Manage and apply an additional certificate authority for a saved Jenkins controller.

## Impact

Controller Settings, settings storage, and the monitor, discovery, and build worker input paths. The app's update publisher trust remains independent.
