## Why

The original TrayNotifier offers Settings and About directly from its tray menu. The Rust app requires reopening the monitor and finding those controls, making a tray-resident application's common navigation unnecessarily indirect.

## What Changes

- Add native Settings and About menu entries and route them to the existing session/window, showing and focusing it.
- Disable Settings when no settings store exists; a stale Settings event may reveal the current page but cannot open an unusable editor.
- Share page navigation with existing buttons. Dismiss unsent job/removal/login confirmations, import previews and sensitive drafts, while retaining server drafts, monitoring state and accepted background work.
- Keep active or uncertain import commits on Settings when either destination is requested; shutdown rejects navigation. Same-frame page navigation prevents newly submitted monitor actions.
- Verify menu labels/enabled state, native event mapping, hidden/visible navigation, import/shutdown precedence, and native fixture pages in both themes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-tray-shell`: native tray page entries, existing-session reveal/focus and shared guarded navigation.

## Impact

Desktop actions, native menu adapter, page buttons, lifecycle/widget tests and user documentation. No new dependency, persistence format, Jenkins request or vault mutation. Windows runtime and real notification activation remain separate platform evidence.
