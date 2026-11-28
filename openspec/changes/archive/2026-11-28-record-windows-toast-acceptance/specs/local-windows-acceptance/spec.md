## ADDED Requirements

### Requirement: Record manual toast activation when requested

The Windows acceptance command SHALL offer an opt-in manual toast stage after automated coverage and extracted-package verification. The stage SHALL use the existing exact native probe for the pinned x64 MSVC target and record its live, retired and closed click observations in the current run's log. The result SHALL record whether manual evidence was requested. A successful opt-in result SHALL require the probe to pass with evidence for all three controls and the normal final source check. A failed probe SHALL retain previously produced evidence. Automated acceptance SHALL run without the manual probe by default.

#### Scenario: Opt in to the interactive probe

- **WHEN** the user selects the manual toast stage and clicks the three notifications on a signed-in Windows desktop
- **THEN** the runner records each successful control with the automated evidence of the same revision

#### Scenario: A probe does not supply the required evidence

- **WHEN** the probe fails, runs zero tests or omits a click witness
- **THEN** the opt-in run fails at the toast stage and preserves the existing coverage and package evidence

#### Scenario: The checkout changes before the manual probe

- **WHEN** the checkout differs from the recorded clean revision after package smoke
- **THEN** the runner fails the manual stage before launching the probe

## MODIFIED Requirements

### Requirement: Bind evidence to the tested revision

Evidence SHALL identify the start commit and platform target, record each completed stage, and indicate success only after the final source check and extracted-package verification pass. A command SHALL preserve existing evidence directories and restore its caller's directory and process settings. Positive publisher signatures and real Jenkins acceptance SHALL remain separate. An automated result without a requested toast probe SHALL NOT imply a manual click result.

#### Scenario: Source changes during a run
- **WHEN** HEAD or worktree cleanliness changes before the final source check
- **THEN** the command fails and leaves a record of its original commit and completed stages
