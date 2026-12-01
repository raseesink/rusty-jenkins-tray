## Context

The native adapter submits through UserNotifications and discards the scheduling receipt. The existing signed-bundle test queries permission. Notification Center can independently report whether an exact request reached its delivered list.

## Goals

Use the application's notification construction and scheduling for a silent fixture, with an isolated bundle and a known request ID for cleanup.

## Decisions

- Add a test-only signer that gives the staged fixture a unique bundle identifier and a distinct display name before signing. It reuses the development bundler's executable validation and temporary staging.
- Run the fixture executable from that signed bundle and check its actual bundle identity before any notification operation. Give the permission query and the operator run separate test entry points.
- Choose the request ID before submitting. Check the delivered list within a fixed deadline and remove the exact pending and delivered entries even if scheduling or observation fails. Report the two stages separately.
- Exercise the same notification builder and scheduling API without exposing any probe command in the shipped app.

## Limits

The operator run needs a signed-in macOS desktop and consent to grant notification permission to the named fixture. macOS can retain a Notifications settings entry for the fixture identity. A delivered entry establishes Notification Center delivery. Banner visibility, system sound and click activation require separate checks.
