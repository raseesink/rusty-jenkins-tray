## Why

The original monitor shows why a project is waiting in the Jenkins queue. The Rust monitor exposes cancellation for eligible queue items and signals stuck status, but ordinary queued work and its reason are hard to see.

## What Changes

Show a queue cue and the optional Jenkins reason in both monitor layouts. Keep queued and running work independent.

## Capabilities

### New Capabilities

- `monitor-queue-state`: Present current queue observations for monitored projects.

### Modified Capabilities

## Impact

The Jenkins snapshot request adds its queue reason field. Monitor presentation uses the accepted snapshot and preserves action admission and tray aggregation.
