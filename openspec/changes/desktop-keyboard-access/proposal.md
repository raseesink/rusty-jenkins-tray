## Why

The original MainForm handles F5 refresh; the Rust monitor currently requires finding and activating its buttons. Direct refresh and search shortcuts restore quick operation and improve access on macOS and Windows.

## What Changes

- Add plain F5 and platform Command/Ctrl+R refresh, with one request per physical press and at most one refresh per frame.
- Add Command/Ctrl+F to focus the monitor search without altering its query; plain Escape clears a focused query and releases search focus.
- Limit shortcuts to the visible active monitor, outside confirmation/build-options dialogs and shutdown. Same-frame navigation/hide/quit takes precedence.
- Expose shortcut hints and test real widget focus, modified/repeated keys and minimum-window operation in both themes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-tray-shell`: direct monitor keyboard refresh/search access and explicit navigation/focus precedence.

## Impact

Desktop event admission, search widget identity, discoverable hints, widget tests and documentation. No new dependency, persistent setting, credential operation or Jenkins write. Refresh uses the existing background monitor lifecycle. Notification click/relaunch and broader platform verification remain separate work.
