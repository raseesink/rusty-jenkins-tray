## Why

A saved controller with zero monitored jobs appears on the monitor. Its card tells users to choose projects in Settings. They still have to find the controller and scroll past its connection editor to reach the picker.

## What Changes

- Offer a keyboard-accessible Choose projects action on each saved controller with zero monitored projects.
- Open Settings with that controller selected and move to the project search and picker.
- Keep discovery and selection rules in the existing picker, including explicit durable selection.

## Capabilities

### Modified Capabilities

- `desktop-project-selection` gains direct entry from the empty-controller monitor card.

## Impact

The monitor's saved-controller cards, Settings navigation, and project picker focus handling.
