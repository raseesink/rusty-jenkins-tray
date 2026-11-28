## Why

The Windows acceptance runner records coverage and the portable package against a clean revision. A separate command exercises native toast activation, so its log and the suite's evidence have to be paired by hand.

## What Changes

- Add an explicit option to run the three-click native probe and retain its log with the same revision's acceptance evidence.
- Refuse to count an empty or incomplete probe as success. Keep automated acceptance available without interaction.

## Capabilities

### Modified Capabilities

- `local-windows-acceptance` gains an opt-in recorded toast stage.

## Impact

The local PowerShell runner, contract fixtures and Windows acceptance documentation.
