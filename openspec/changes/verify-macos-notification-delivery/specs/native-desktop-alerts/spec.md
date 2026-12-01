## ADDED Requirements

### Requirement: Verify macOS Notification Center delivery explicitly

The project SHALL provide an opt-in macOS delivery probe that uses a temporary signed app with a distinct generated bundle identity and a silent fixture request. The probe SHALL check that identity before accessing notification permission, and SHALL avoid reading the user's app settings, Jenkins controllers and credential store. The probe SHALL use bounded operations, require the exact request identifier among delivered notifications before reporting delivery, and attempt removal of its exact pending and delivered request on success or failure. Automated verification of the signed probe bundle SHALL query permission without prompting or sending. Delivery evidence SHALL describe the Notification Center entry, with banner visibility, audibility and activation left to separate checks.

#### Scenario: Operator grants fixture authorization

- **WHEN** an operator explicitly runs the probe, grants its temporary app permission, and Notification Center lists the submitted fixture request
- **THEN** the probe reports the matching delivery and removes its owned notification

#### Scenario: Delivery stays unobserved

- **WHEN** macOS accepts scheduling but the exact request does not appear within the observation deadline
- **THEN** the probe reports a delivery failure and attempts cleanup of its owned request

#### Scenario: Automated check of the fixture

- **WHEN** the default automated native smoke inspects the isolated signed bundle
- **THEN** it checks its identity and authorization status without requesting permission or sending a notification
