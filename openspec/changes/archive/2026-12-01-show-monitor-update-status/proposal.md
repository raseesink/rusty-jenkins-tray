## Why

The original monitor's update command immediately revealed progress or an outcome. The Rust monitor already checks manually and opens About, but its disabled button is unexplained when a check is unavailable or underway. Automatic outcomes are also visible only after opening About, where update information can start below the fold.

## What Changes

- Show the latest application update status in the toolbar of both monitor layouts, beside Check for updates.
- Make the status a keyboard-operable route to the existing About update section, including when a manual request is unavailable.
- Bring update status into view when entering About from either toolbar control and preserve the existing single-check admission and navigation precedence.

## Capabilities

### New Capabilities

### Modified Capabilities

- `background-update-checks` gains monitor status visibility and direct navigation to update details.

## Impact

The shared egui monitor toolbar, About scroll area, desktop tests and update documentation change. Both controls use the existing signed update service and About controls.
