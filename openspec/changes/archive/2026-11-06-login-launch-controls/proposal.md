## Why

The original Windows installer creates a per-user Startup shortcut. Rust now supports background startup and duplicate-session ownership, but users still cannot configure automatic login launch on either target platform.

## What Changes

- Add explicit Settings controls to inspect, enable, disable and confirm replacement of a recognized prior login registration.
- Register the captured installed executable and resolved settings path with background mode using a macOS user LaunchAgent or Windows current-user Run entry.
- Preserve the macOS 11 baseline, require the expected app bundle on macOS, quote Windows paths safely and enforce its command-length limit.
- Serialize registration changes across cooperating configurations, compare the inspected value before mutation and protect unrecognized/changed registrations.
- Keep OS work off the UI thread, retain accepted changes through hide/navigation/Quit and report configured state without claiming OS permission or actual login execution.

## Capabilities

### New Capabilities

- `login-launch`: explicit per-user native login registration, exact captured identity, conservative replacement and responsive management.

### Modified Capabilities

None.

## Impact

New portable registration/model/worker and native storage adapters, desktop Settings/launcher/shutdown integration, tests and documentation. Reuses existing dependencies and background/session ownership. No settings schema change or automatic registration. Tests use disposable files/registry locations and fixture services; no development checkout will be registered. Actual Windows/login-session verification and signed public delivery remain separate evidence requirements.
