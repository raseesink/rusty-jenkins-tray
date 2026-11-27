## ADDED Requirements

### Requirement: Optionally group unstable results with failed notification events

Settings SHALL let the user persist a choice to classify unstable builds as failed for future notification transitions. Existing settings SHALL default to their current distinct unstable categories. When enabled, the policy SHALL classify both the previous and current raw result using the same rule before selecting the event kind. Event filters SHALL apply to the selected kind. Raw results, tray health and acknowledgement rules SHALL retain their existing meaning. Saving the preference SHALL preserve history, avoid replay and require no extra Jenkins refresh.

#### Scenario: A failed build is followed by an unstable build
- **WHEN** a new build completes unstable following a failed build and the option is enabled
- **THEN** the event is still failing and its raw result remains unstable

#### Scenario: The user enables the option after an unstable build
- **WHEN** the user saves the preference and Jenkins repeats the same completed build
- **THEN** the app emits no new event for that build

#### Scenario: An accepted alert is waiting for permission
- **WHEN** the user changes only the unstable classification and an accepted alert is waiting for permission
- **THEN** the pending alert continues with its original classification
