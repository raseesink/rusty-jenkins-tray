## Why

A second foreground launch currently fails with AlreadyRunning while the owning session can remain hidden. Reopening that existing window is expected desktop behavior and a prerequisite for later notification relaunch routing.

## What Changes

- Send one coalesced, settings-scoped Open request from duplicate foreground startup without reading configuration, credentials or starting services.
- Let the existing session consume the request and use its normal Open action; background duplicates stay silent and Quit never reopens.
- Use a fixed empty-file mailbox beside the resolved settings target, with no sockets, payloads, project URLs or external commands; reject conflicting/symlink artifacts without overwriting them.
- Preserve ownership through service teardown and retain all fixture smoke isolation and native checks.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-instance-lifecycle`: duplicate foreground launches request reveal of the existing session instead of returning only an already-running error.

## Impact

Instance ownership/mailbox helpers, native duplicate startup and logic callbacks, cross-process/lifecycle tests and documentation. No notification callback or URL-protocol registration yet; notification activation/relaunch remains incomplete until its separate OS integration is implemented and verified.
