## Why

Users following hundreds of jobs need to compare statuses and build dates without opening individual cards. A reproducible release fixture will show where rendering and background work spend time as the monitor grows.

## What Changes

- Add a dense Table layout with persistent column headers, sorting, controller grouping and an all-controller comparison mode.
- Reuse the monitor filters, actions and details, and show how many jobs match.
- Persist the selected layout and read the earlier Compact preference.
- Measure the release baseline and outcome at three job counts, then address measured scaling costs.

## Capabilities

### New Capabilities

- `monitor-table-view` for observing and comparing jobs in a dense table.

### Modified Capabilities

- `compact-monitor-view` for a shared three-layout selector and compatibility with saved layouts.
- `monitor-build-history-order` to scope its existing toolbar sort to Detailed and Compact.
- `desktop-tray-shell` to share filtering and match counts across the monitor.

## Impact

Desktop presentation, settings serialization, monitor rendering and tray scheduling, release fixture tooling, and native acceptance evidence.
