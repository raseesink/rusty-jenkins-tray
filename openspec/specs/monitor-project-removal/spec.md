# Monitor project removal Specification

## Purpose

Let users stop monitoring individual Jenkins projects from their cards with durable, identity-scoped changes and no changes to remote jobs or builds.

## Requirements

### Requirement: Stop monitoring from a job card
Each monitored card SHALL provide a keyboard-accessible Stop monitoring action when a persistent settings service is available and the application is not quitting. Its tooltip SHALL explain that only local monitoring stops. The action SHALL deselect the exact normalized controller/relative-job identity from the card, including encoded nested jobs or jobs missing in discovery, without depending on the selected Settings controller or unsaved form drafts. Other selected jobs/controllers, event/delivery preferences, server drafts and credentials SHALL remain unchanged. Already-absent targets SHALL be idempotent no-ops without another write or refresh.

#### Scenario: Different controller is being edited
- **WHEN** the user stops monitoring a card while Settings holds an unsaved draft for another controller
- **THEN** only the card's saved selection is removed and the draft remains intact

### Requirement: Publish only after durable deselection
Deselection SHALL persist atomically before desktop configuration/report/tray policy changes or a new refresh is requested. Successful changes SHALL immediately remove the card and its effective status, prune its acknowledgement/transition history, invalidate queued alerts and request a fresh polling revision. Old reports SHALL NOT restore removed jobs. Historical activity entries SHALL remain. Re-selection through Settings SHALL remain possible with a silent new baseline.

#### Scenario: Old refresh completes after removal
- **WHEN** a job is removed while an older polling revision is still running
- **THEN** its eventual report cannot restore that job to the window or tray

### Requirement: Preserve committed state on failure
A failed save SHALL retain the prior committed desktop/settings configuration, report, tray policy and monitored row, request no refresh and show a redacted removal error on the monitor. A successful later attempt SHALL clear that error. If saving succeeds but refresh submission fails, the durable removal SHALL remain effective and worker failure SHALL stay explicit. With no settings service or after Quit starts, the action SHALL be disabled or a no-op.

#### Scenario: Settings destination cannot be replaced
- **WHEN** Stop monitoring cannot save the changed selection
- **THEN** the card remains monitored, no revision is advanced and a visible redacted save error allows a later retry

### Requirement: Limit removal to local monitoring
Stop monitoring SHALL NOT issue a Jenkins write, cancel an accepted build submission, delete a job/build or mutate credential storage. Pending build work SHALL finish under its captured identity, and its result SHALL NOT be attached to another row. Settings discovery choices SHALL reflect the committed deselection without silently reselecting the project.

#### Scenario: Build submission is in flight
- **WHEN** the project is removed while its explicit build submission is running
- **THEN** removal changes monitoring only and the original submission finishes once without retargeting
