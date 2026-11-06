## ADDED Requirements

### Requirement: Show saved servers awaiting project selection
The monitor SHALL show each configured server with zero selected projects, including its saved display name and endpoint, and explain that the server is saved but projects must be chosen in Settings before monitoring starts. This context SHALL remain visible before any refresh report and independently of job search. It SHALL NOT fabricate job/build health, select projects automatically or change settings.

#### Scenario: Restart after saving a server without selecting projects
- **WHEN** a user saves a server, quits and restarts with the same settings target
- **THEN** its saved name and endpoint remain visible on the monitor with a no-projects-selected explanation, and Settings retains the editable server

#### Scenario: Search cannot hide configuration context
- **WHEN** a job search matches no jobs while a saved server has no selected projects
- **THEN** the saved-server context remains visible alongside the job-search result message
