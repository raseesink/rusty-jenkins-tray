## ADDED Requirements

### Requirement: Real scoped queue cancellation acceptance
The explicit restricted-controller profile SHALL submit a deliberately blocked synthetic job as administrator, capture its queue identity through a production readable snapshot and test production cancellation with a reader lacking Cancel permission and a user unable to read that job. Each denied request SHALL return the pinned controller's explicit redacted HTTP failure and retain that exact queued identity without creating a completed build. Authorized administrator cancellation SHALL be acknowledged and followed by observed absence, without inventing a build result. A subsequent request for the retired ID SHALL report an explicit HTTP failure rather than success. The test SHALL retain existing pinned plugins, role grants, bounded observations, fixed output and owned cleanup; default tests SHALL not launch a controller or download artifacts. Execution evidence SHALL distinguish macOS from unexecuted Windows behavior.

#### Scenario: Read permission does not grant cancellation
- **WHEN** a reader lacking Cancel permission requests cancellation of its observed blocked item
- **THEN** cancellation fails explicitly and an independent administrator observation retains that exact ID and no completed build

#### Scenario: Queue item is hidden from the caller
- **WHEN** a user unable to read the blocked job attempts the captured cancellation
- **THEN** the controller reports unavailable and the administrator still observes that exact queued item

#### Scenario: Authorized removal and retired identity
- **WHEN** the administrator cancels the observed item and later requests that retired ID again
- **THEN** the first acknowledgement is followed by observed absence without a completed build and the second request retains the explicit HTTP failure
