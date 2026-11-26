## ADDED Requirements

### Requirement: Show when the monitor last checked Jenkins
The monitor SHALL show the completion time in explicitly labeled UTC for the latest accepted, non-cancelled batch in this session that checked at least one selected job. Failed reads SHALL still count as check attempts and their existing stale/error states SHALL remain visible. The time SHALL come from the worker at batch completion. The label SHALL be readable near search in both themes at the supported minimum window size.

#### Scenario: Check completes with a read error
- **WHEN** the worker completes a current batch with one or more selected jobs and a read fails
- **THEN** the last-check label advances to the batch completion time and the affected job still shows its error

#### Scenario: Last check stays accurate during refresh
- **WHEN** a refresh is requested or the monitor receives an obsolete, cancelled or empty batch
- **THEN** the last-check label keeps the previous qualifying time, or remains absent before the first qualifying result
