## Why

The hosted macOS ordinary suite now passes, but two loose native smokes fail at about 4.5 seconds while the signed-bundle smoke passes. Inspection finds that exact wall-clock phase matching can skip actions/captures and that the fixed four-second Quit can precede required evidence under load.

## What Changes

- Gate each fixture lifecycle transition on the evidence required from the prior phase, retaining every existing required bit.
- Exercise all eight native icon frames through an explicit fixture animation clock rather than hoping the renderer samples every wall-clock slot.
- Retain a bounded watchdog that requests clean shutdown but still fails missing evidence; report fixed missing-bit diagnostics without backend text or paths.
- Extend isolated failure diagnostics to both hosted OS jobs and record the current run's actual outcome without assuming the Windows cause.

## Capabilities

### New Capabilities

None. This fixes the existing native smoke verification contract; skip_specs is intentional.

### Modified Capabilities

None. Interactive/background application behavior, normal real-time animation and all existing native evidence requirements remain unchanged.

## Impact

The shipping --smoke fixture sequencer and its deterministic/native tests, workflow diagnostics and evidence documentation. No renderer substitution, native-test skipping, requirement-bit removal, coverage exemption, trust-store mutation or signing provisioning.
