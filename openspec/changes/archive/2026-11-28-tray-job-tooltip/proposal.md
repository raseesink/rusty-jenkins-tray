## Why

The original Jenkins Tray tooltip identifies projects that need attention. The Rust tray shows aggregate health and activity, so users currently have to open the monitor to find an affected job.

## What Changes

- Keep the existing tray health header and add up to two job names with their effective statuses and a remaining count.
- Update the tooltip independently from icon animation.
- Keep the tooltip within the Windows notification-area length limit on both platforms.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tray-presentation` adds a bounded job summary.
- `desktop-tray-shell` refreshes native tooltip content independently of icon pixels.

## Impact

The desktop, notification state and native tray adapters share the affected job observations. The monitor's own status labels stay concise.
