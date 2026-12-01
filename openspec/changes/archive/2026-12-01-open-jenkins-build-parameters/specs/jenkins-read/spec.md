## ADDED Requirements

### Requirement: Observe Jenkins build parameter availability
A selected job snapshot SHALL request its property classes and optional buildable flag. The snapshot SHALL retain whether a property has the exact core Jenkins class `hudson.model.ParametersDefinitionProperty` and whether buildability is explicitly true or false. Omitted, null or unrecognized optional metadata SHALL leave other snapshot data readable. Parameter definitions and values SHALL NOT be retained.

#### Scenario: Positive parameter property
- **WHEN** a selected job includes the exact core build-parameter property alongside unrelated properties
- **THEN** the snapshot observes parameter availability and the supplied buildability flag without retaining definitions or values

#### Scenario: Optional property metadata
- **WHEN** the marker is absent or optional metadata has an incompatible shape
- **THEN** only an exact marker identifies a parameterized job and the rest of the snapshot remains readable
