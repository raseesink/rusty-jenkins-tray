## Why

The original monitor exposed each project's address. The Rust monitor opens
the project in a browser, but users need the address itself to verify a target
or share an encoded folder or branch link.

## What Changes

- Show the validated address inside the job's existing details disclosure in
  both monitor layouts.
- Add a keyboard-operable copy action using the same address as Open project.

## Capabilities

### Modified Capabilities

- `desktop-tray-shell` gains a visible, copyable Jenkins project address.

## Impact

The job details widget, existing navigation and clipboard paths, and desktop
fixture coverage.
