## Why

The original Jenkins Tray shows when stuck work entered the queue. The Rust monitor shows the queue reason and stuck state but leaves out the entry time.

## What Changes

Show the controller-reported queue entry time in UTC in both monitor layouts. Keep the queue cue available when the timestamp is absent or unusable.

## Capabilities

### New Capabilities

### Modified Capabilities

- `monitor-queue-state`: Show the queue entry time for current observed items.

## Impact

Extend the existing Jenkins snapshot projection and the shared queue row. The timestamp is presentation metadata and has no effect on tray health or cancellation.
