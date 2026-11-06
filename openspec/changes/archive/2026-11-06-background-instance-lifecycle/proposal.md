## Why

Launch-at-login can race a manual launch, and the current desktop has no ownership guard despite settings requiring one writable owner. Establish background startup and single-session ownership before exposing persistent OS registration.

## What Changes

- Hold a nonblocking OS file lock per resolved settings path before opening configuration, vaults, workers or a tray; retain it through shutdown and release automatically on process exit.
- Exit duplicate background launches successfully without services or writes; report a redacted already-running error for duplicate interactive launches, directing users to the existing tray.
- Add `--background` to start with a hidden window and functioning tray; Open shows it, and tray failure cannot leave a hidden orphan.
- Keep smoke mode isolated from real instance locks/settings, and verify real native background startup/reopen/shutdown with fixture services.

## Capabilities

### New Capabilities

- `desktop-instance-lifecycle`: one cooperating process per resolved settings path, with explicit duplicate behavior and OS-owned lifetime.

### Modified Capabilities

- `desktop-tray-shell`: optional hidden background startup and isolated native verification.

## Impact

Desktop launcher, launch option parser, instance ownership module, native lifecycle tests, smoke gate and documentation. Reuses standard Rust file locking and existing dependencies. No automatic registration or writes to login/startup locations. OS registration controls follow this prerequisite; cross-process focus/IPC, arbitrary external editors and hard-link aliases are outside this cycle.
