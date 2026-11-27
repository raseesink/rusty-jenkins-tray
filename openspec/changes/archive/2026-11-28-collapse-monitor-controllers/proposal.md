## Why

The original Jenkins Tray groups jobs under expandable server rows. In the Rust monitor, a large controller can push the next controller far below the viewport, even in compact view.

## What Changes

Add a keyboard-operable disclosure for each controller that has matching monitored jobs. Groups start expanded. Search reveals all matches and preserves the unfiltered disclosure choices.

## Capabilities

### New Capabilities

### Modified Capabilities

- `desktop-tray-shell`: Collapse and expand individual controller groups in the monitor.

## Impact

This changes monitor presentation in both layouts. Group disclosure is session-local.
