## ADDED Requirements

### Requirement: Cancel incomplete traversal cooperatively
Discovery SHALL offer a cancellation predicate checked before the root request, between resource reads and before publishing success. Cancellation SHALL return an explicit cancelled result without partial successful output. An already-running bounded HTTP read MAY finish before cancellation takes effect. Existing non-cancellable discovery SHALL preserve its behavior.

#### Scenario: Cancel after the controller read
- **WHEN** cancellation is requested while reading the controller's children
- **THEN** no later subtree request starts and no successful partial list is returned
