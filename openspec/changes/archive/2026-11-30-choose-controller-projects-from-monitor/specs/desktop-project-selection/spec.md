## ADDED Requirements

### Requirement: Open a saved controller's project picker from the monitor

Each saved controller with zero monitored projects SHALL offer a keyboard-operable Choose projects action. With Settings available, activation SHALL open that saved controller in Settings and bring project search into view and focus. The action SHALL use existing discovery and SHALL keep saved choices and monitor polling unchanged until a durable selection change. The action SHALL be unavailable when Settings cannot accept the request.

#### Scenario: Choose projects for one of several saved controllers
- **WHEN** the user activates Choose projects on a saved controller's monitor card
- **THEN** its project picker opens with project search ready for keyboard input
- **AND** another controller's projects cannot populate that picker

#### Scenario: Leave without choosing any projects
- **WHEN** the user opens the picker from the monitor and returns without changing a selection
- **THEN** the saved configuration and current polling revision remain unchanged
