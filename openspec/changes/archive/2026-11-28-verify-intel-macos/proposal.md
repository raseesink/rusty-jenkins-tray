## Why

The app declares Intel macOS support. The local native gate previously exercised only the host architecture. Running the Intel build under Rosetta can verify the actual executable, bundle and tray on this machine.

## What Changes

- Add a macOS Intel coverage invocation with isolated reports and build output.
- Verify the Intel executable runs its native fixture suite and the signed development bundle survives a ZIP round trip.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `macos-app-bundle` gains an Intel runtime and coverage gate.

## Impact

The coverage script and platform verification documentation gain an opt-in Intel target. The default gate stays available through its current command.
