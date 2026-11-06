# Jenkins queue cancellation Specification

## Purpose

Provide explicit controller-scoped cancellation of an observed Jenkins queue item with exact identity and honest request outcomes.

## Requirements

### Requirement: Cancel one exact controller queue identity
The client SHALL accept a captured queue ID only in the range 1 through 9223372036854775807 and send one POST to the configured controller context followed by queue/cancelItem?id=<decimal ID>. Invalid IDs SHALL fail explicitly before any networking. Queue cancellation SHALL NOT use a job build endpoint, abort a numbered build, substitute another ID or send project build tokens or cause fields.

#### Scenario: Controller with a context path
- **WHEN** cancellation is requested for queue ID 42 on a controller rooted at /jenkins/
- **THEN** the client sends exactly one POST to /jenkins/queue/cancelItem?id=42

#### Scenario: Unsupported queue ID
- **WHEN** cancellation is requested for zero or an ID above the signed 64-bit maximum
- **THEN** it fails with an invalid-ID error without a crumb request or POST

### Requirement: Reuse bounded controller authentication without replay
Cancellation SHALL retain the existing controller API-token authentication or anonymous crumb/cookie preparation, bounded preparation validation, TLS verification, timeouts and refusal to follow redirects or retry transport failures. Preparation failure SHALL prevent the POST. Errors SHALL exclude credentials, response bodies and crumb values.

#### Scenario: Anonymous controller requires CSRF protection
- **WHEN** anonymous preparation returns a valid crumb and session cookie
- **THEN** the single cancellation POST carries both without controller credentials or build options

#### Scenario: POST response is lost
- **WHEN** cancellation may have been accepted but its POST response is lost or times out
- **THEN** the client reports an uncertain outcome without repeating the request

### Requirement: Distinguish acknowledgement from unavailable work
Only HTTP 204 SHALL acknowledge cancellation. HTTP 404 SHALL remain an explicit HTTP failure because the item may have left the queue or may be unreadable; it SHALL NOT imply successful cancellation or abort. All other statuses, including 200, 202 and redirects, SHALL remain redacted HTTP failures. Acknowledgement SHALL NOT rewrite monitored build or queue state.

#### Scenario: Queue item is no longer available
- **WHEN** Jenkins returns HTTP 404
- **THEN** the client returns that failure and never cancels a replacement or aborts a running build

#### Scenario: Login redirect
- **WHEN** the cancellation endpoint returns a redirect
- **THEN** the client reports its status without following the Location or sending a second request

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
