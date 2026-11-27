## Why

The original monitor opens the relevant Jenkins page on a job-title double-click. The Rust monitor currently offers this shortcut only in detailed view, so switching to compact view adds clicks to a frequent investigation action.

## What Changes

- Support contextual double-click navigation in both monitor layouts.
- Keep single-click and keyboard disclosure in compact view. The second click in a double-click gesture opens Jenkins without toggling disclosure again.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `job-browser-actions` covers both monitor layouts and the compact click sequence.

## Impact

The shared desktop monitor and its widget tests change. Browser destinations continue to use the existing Jenkins URL validation.
