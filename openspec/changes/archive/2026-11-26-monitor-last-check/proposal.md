## Why

The original Jenkins Tray shows when it last checked the controller. The Rust monitor shows build times and individual read errors. A compact last-check label lets users see when monitoring last completed a batch.

## What Changes

- Show the UTC completion time of the latest accepted, non-cancelled batch that checked at least one job.
- Keep the previous time during refresh, cancellation or worker failure. Replace it when the active polling revision completes a qualifying batch, including a batch with read errors.
- Keep the label and its timestamp in the current desktop session.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-tray-shell` gains a last-check timestamp near search.

## Impact

The polling worker's report envelope carries completion time to the desktop. The monitor continues to schedule refreshes with its existing monotonic clock.
