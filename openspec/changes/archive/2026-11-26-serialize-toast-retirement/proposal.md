## Why

Toast callbacks currently check the retired flag separately from publishing
the owning session's Open request. An overlapping callback can observe a
live ticket and publish after retirement has already returned.

## What Changes

- Serialize each registration's retirement with publication of an Open request.
- Keep native callbacks nonblocking and coalesce simultaneous clicks on a
  registration. Preserve already queued requests and the service-close gate.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. The implementation enforces the existing Windows toast retirement rule.

## Impact

Portable activation ticket synchronization and regression tests. Native API
selection, user settings and notification payloads remain the same.
