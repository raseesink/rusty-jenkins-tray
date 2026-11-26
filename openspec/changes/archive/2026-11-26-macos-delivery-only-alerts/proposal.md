## Why

The macOS adapter requests a response handle for each delivery and drops it
after scheduling. If a queued send times out before the platform registers
its response sender, dropping the guard cannot remove that later sender.

## What Changes

- Use the dependency's delivery-only API for alerts whose responses are unused.
- Verify that the adapter's scheduling boundary returns a delivery identifier
  and retains the existing bounded timeout and fixed error handling.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. This is an ownership correction with no user-facing behavior change.

## Impact

The macOS notification adapter. Permission controls, sound, notification
content and callback support retain their existing behavior.
