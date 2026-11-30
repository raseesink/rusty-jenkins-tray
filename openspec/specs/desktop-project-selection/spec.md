# Desktop project selection

## Purpose

Let users discover Jenkins projects and durably choose monitoring targets from the desktop without blocking its event thread.

## Requirements

### Requirement: Discover saved-controller projects in the background
Selecting a saved controller or requesting reload SHALL discover its hierarchical leaf jobs on a background worker using that controller's secure-store identity, bounded HTTP deadlines and a resource budget. Loading, failure, empty and no-search-match states SHALL be readable. Store failures SHALL NOT silently downgrade authentication. Discovery SHALL NOT change saved monitoring choices.

#### Scenario: Discovery fails
- **WHEN** a controller cannot be fully discovered
- **THEN** the UI shows a redacted error and retains its saved monitoring choices

### Requirement: Reject superseded discovery and stop cooperatively
Only results matching the current controller and latest discovery revision SHALL be accepted. Server switches, removal, relocation, reload and cancellation SHALL invalidate obsolete results. Discovery SHALL serialize work and coalesce queued requests. Quit SHALL stop queued discovery, remain responsive until the current bounded operation returns, then join its worker before closing.

#### Scenario: Switch during a read
- **WHEN** the user selects another controller before discovery finishes
- **THEN** the first controller's result cannot populate the second controller's project list

### Requirement: Select projects durably from Settings
The UI SHALL search full hierarchical names without case sensitivity and support individual checkboxes, selecting/deselecting visible projects, and clearing every choice for the current controller. Changes SHALL save atomically before publishing to desktop monitoring under a fresh revision. Storage failures SHALL preserve prior choices and be explicit. Other controllers and unmentioned choices SHALL remain unchanged.

#### Scenario: Filtered bulk selection
- **WHEN** the user selects the projects visible under a search filter
- **THEN** only those choices change and polling uses the durably updated configuration

### Requirement: Retain absent selected projects
Saved selections absent from the latest discovery SHALL remain visible as saved/unavailable choices and SHALL NOT be silently deselected. Users SHALL be able to uncheck them or clear all choices. Empty discovery SHALL remain distinct from failure and from filtering all results away.

#### Scenario: Temporarily absent job
- **WHEN** a previously selected job disappears from successful discovery
- **THEN** it remains monitored and can still be explicitly deselected from Settings

### Requirement: Open a saved controller's project picker from the monitor

Each saved controller with zero monitored projects SHALL offer a keyboard-operable Choose projects action. Each visible monitor group with monitored projects SHALL offer a keyboard-operable Manage projects action in both layouts, including when its jobs are collapsed or filtered. With Settings available, activation SHALL open that saved controller in the Servers and projects category of Settings regardless of the previous category and bring project search into view and focus. The action SHALL use existing discovery and SHALL keep saved choices and monitor polling unchanged until a durable selection change. The action SHALL be unavailable when Settings cannot accept the request.

#### Scenario: Choose projects for one of several saved controllers
- **WHEN** the user activates Choose projects on a saved controller's monitor card
- **THEN** its project picker opens with project search ready for keyboard input
- **AND** another controller's projects cannot populate that picker

#### Scenario: Manage a populated group
- **WHEN** the user activates Manage projects from a visible populated controller group
- **THEN** its project picker opens with the existing selections and project search ready for keyboard input
- **AND** the monitor keeps that group's disclosure state when the user returns

#### Scenario: Leave without choosing any projects
- **WHEN** the user opens the picker from the monitor and returns without changing a selection
- **THEN** the saved configuration and current polling revision remain unchanged
