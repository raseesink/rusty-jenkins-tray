## Why

The original exposes a persistent Check for updates preference, but configured Rust builds always start and repeat checks. Users need to control automatic network activity while retaining deliberate manual checks.

## What Changes

- Persist an automatic-update-checks boolean, defaulting to enabled for compatibility with the original and older Rust settings.
- Add an immediately saved Settings checkbox with explicit save-failure feedback.
- Apply the preference before startup scheduling and after successful saves; disabling prevents subsequent automatic checks while accepted work finishes normally.
- Keep manual checks available, enable without overlap, preserve Jenkins/alert behavior and explain the policy in Settings/About.

## Capabilities

### New Capabilities

- `automatic-update-preference`: durable editing and live automatic-check control.

### Modified Capabilities

- `background-update-checks`: condition automatic startup/hourly scheduling on the saved preference while preserving manual admission.

## Impact

Non-secret settings, update-service scheduling and desktop Settings/About integration. No dependencies or trust-input changes. No Claim plugin support, public feed provisioning, downloads or installation.
