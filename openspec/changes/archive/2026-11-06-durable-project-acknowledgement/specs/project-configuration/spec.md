## ADDED Requirements

### Requirement: Persist selected project acknowledgements
Each selected project SHALL have a saved acknowledgement defaulting to false when absent in existing version-one or version-two documents. Explicit acknowledgement values SHALL be booleans. Setting or clearing acknowledgement SHALL require a currently selected controller/project and SHALL use the same atomic persistence guarantees as other settings. Endpoint relocation and label/selection-name edits SHALL preserve acknowledgement; deselection, clearing selections and controller removal SHALL discard it. Failed batch edits SHALL preserve acknowledgement together with selection.

#### Scenario: Restart with an acknowledged project
- **WHEN** a selected project is acknowledged and a fresh store opens its saved configuration
- **THEN** the project remains acknowledged and an older document without the field loads unacknowledged

#### Scenario: Deselect and reselect
- **WHEN** an acknowledged project is deselected and later selected again
- **THEN** it starts unacknowledged while other projects retain their saved state

#### Scenario: Invalid acknowledgement document
- **WHEN** a stored acknowledgement has a non-boolean value
- **THEN** loading fails explicitly and preserves the input bytes

#### Scenario: Controller relocation
- **WHEN** a controller endpoint or display label changes successfully
- **THEN** acknowledgement remains associated with its selected relative job path
