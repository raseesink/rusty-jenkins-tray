## ADDED Requirements

### Requirement: Show the latest running-build estimate on the card
A job card SHALL show estimated time remaining, the estimate boundary, or time over the estimate for a freshly observed, explicitly running last build with a usable scheduling timestamp and positive estimate. The calculation SHALL use the accepted batch completion time and SHALL stay fixed between polling results. The label SHALL remain readable near the build number and indicate that it comes from an estimate. Stale, cancelled, completed and unconfirmed observations SHALL omit the label. Missing or future timestamps SHALL omit the label. The computation SHALL handle the complete supported numeric range and SHALL preserve raw job state, build actions and existing detail values.

#### Scenario: Running build has timing information
- **WHEN** an accepted batch reports an explicitly running build with a timestamp and positive estimate
- **THEN** the card shows the remaining or overrun duration based on the batch completion time

#### Scenario: Previously running build can no longer be estimated
- **WHEN** that observation becomes stale, cancelled, completed, or lacks usable timing
- **THEN** the estimate disappears and existing build details and error cues remain available
