## Why

The user reported that a repo-run save appeared lost after restart. Read-only inspection found yesterday's default macOS file already contains one server with no selected projects; the monitor currently hides such servers, leaving only a generic empty-state message. This establishes a presentation gap, not the cause of the user's original report.

## What Changes

- Add a separate-process desktop-widget Save server → Quit → restart regression using the normal settings resolver and instance ownership, with isolated configuration directories and changed working directories.
- Show saved servers that have no selected projects on the monitor, independently of refresh results and job search, explaining that project selection is still required.
- Preserve existing persistence and selection semantics and document actual reproduction limits.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-controller-settings`: Keep saved-but-unmonitored server context visible after restart.

## Impact

Monitor UI, separate-process/widget regressions and documentation. No configuration schema or storage behavior change. Native automation of physical clicks in `cargo run` remains unavailable because macOS denies System Events access; tests exercise the production desktop widget/save/load paths rather than claiming that unobserved native scenario is reproduced.
