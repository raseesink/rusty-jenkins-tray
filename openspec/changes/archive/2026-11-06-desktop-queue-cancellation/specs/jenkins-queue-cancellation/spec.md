## ADDED Requirements

### Requirement: Confirm only a current observed queue target
The desktop SHALL offer a keyboard-accessible Cancel queued build action only for a selected job in the latest accepted non-cancelled report from a healthy monitor, with no job read error and an explicit queue ID in the supported positive signed-64-bit range. Running build state, stuck state, previous-result color and acknowledgement SHALL NOT determine queue eligibility. Confirmation SHALL name the captured controller/job and exact queue ID and revalidate that identity before dispatch; missing, changed or stale observations SHALL disable confirmation without substituting another item. Cancel, prompt close, Hide, Settings navigation, deselection and Quit SHALL discard an undispatched prompt. Opening queue cancellation or build abort SHALL replace the other undispatched action prompt.

#### Scenario: Replacement item appears while confirming
- **WHEN** confirmation captures item 42 and the latest accepted observation contains item 43
- **THEN** the prompt still names 42, cannot submit either ID, and requires a new deliberate choice

#### Scenario: Running job also has queued work
- **WHEN** a healthy selected job has both an observed running build and a supported queue ID
- **THEN** queue cancellation remains available independently and never becomes numbered build abort

#### Scenario: Alternate action is rejected
- **WHEN** queue confirmation is open and an abort attempt is rejected because no eligible running build exists
- **THEN** the valid queue confirmation remains available without dispatching or retargeting

#### Scenario: Confirmation is dismissed
- **WHEN** an undispatched prompt is cancelled, closed or invalidated by navigation, hiding, deselection or Quit
- **THEN** it cannot issue a cancellation POST, including through a same-frame Confirm event

### Requirement: Share captured queue cancellation lifecycle and feedback
Queue cancellation SHALL use the run/abort action slot, including pending build-option mutation guards and stopped-state rejection. Accepted work SHALL retain the original job/controller, operation kind and queue ID through report/selection changes and responsive Quit. The source SHALL use controller credentials only; vault failure SHALL prevent dispatch and project build options SHALL neither be loaded nor sent. Pending/result feedback SHALL name the captured queue ID and SHALL NOT claim a build was queued or aborted. A 204 acknowledgement SHALL request fresh monitoring without rewriting raw observations or claiming final state. A 404 SHALL explain the item is no longer available or readable without claiming success. Errors, uncertain outcomes and worker panics SHALL remain redacted and advise checking Jenkins; no refresh, hide, cancellation of monitoring or settings change SHALL replay accepted work. Smoke mode SHALL never send queue cancellations.

#### Scenario: Queue item starts before cancellation reaches Jenkins
- **WHEN** the captured cancellation receives HTTP 404
- **THEN** feedback identifies that queue item as unavailable or unreadable, without cancelling a replacement or stopping the running build

#### Scenario: Quit with dispatched cancellation
- **WHEN** a queue cancellation is pending and Quit is requested
- **THEN** new actions are rejected, the event loop remains responsive, and shutdown waits for the captured action to finish exactly once

#### Scenario: Cancellation acknowledgement
- **WHEN** Jenkins acknowledges the captured cancellation
- **THEN** feedback names that queue ID, monitoring requests a fresh revision and raw queue/build state remains unchanged until observed again
