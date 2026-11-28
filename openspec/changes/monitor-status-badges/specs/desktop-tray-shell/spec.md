## ADDED Requirements

### Requirement: Distinguish each project's status with a readable badge

Both monitor layouts SHALL present a job's raw result and current activity qualifiers in a dedicated status badge with its existing details tooltip. Badge text SHALL remain accessible and readable in both themes, with minimum 4.5:1 contrast against the badge background. The compact layout SHALL wrap adjacent controls and observations as needed at the minimum window size. Acknowledgement SHALL continue to influence aggregate tray status independently of the raw result in the badge.

#### Scenario: Scan a running failure

- **WHEN** a matching job is running with a failed result
- **THEN** both monitor layouts present the failed result and building activity together in readable badge text

#### Scenario: Acknowledge a failure

- **WHEN** the user acknowledges a failed job
- **THEN** its job badge continues to show the raw failure while the tray reflects effective health
