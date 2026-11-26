## ADDED Requirements

### Requirement: Guard Run build during action confirmation
The monitor SHALL disable Run build while a build abort or queue cancellation confirmation is open. Existing confirmation controls and revalidation SHALL remain available.

#### Scenario: Confirmation overlaps a job card
- **WHEN** an abort or queue cancellation confirmation overlaps the job card
- **THEN** input to the confirmation cannot activate the underlying Run build control
