# Jenkins build abort Specification

## Purpose

Let users explicitly request stopping an observed numbered Jenkins build without retargeting a newer build or blocking the desktop.

## Requirements

### Requirement: Abort only an explicitly observed running target
Abort eligibility SHALL require a healthy monitoring service and a selected job in the latest accepted non-cancelled report, no read error, and an explicit running flag plus positive build number in its observed last-build data. Acknowledgement and previous-result color SHALL NOT determine eligibility. The card SHALL provide a keyboard-accessible Abort build action and a confirmation naming the captured controller/job and build number. Confirmation SHALL be revalidated against the current eligible target; changed/missing/stale/completed observations SHALL disable it rather than substituting another build. Cancel, dialog close, hiding, settings navigation, deselection and Quit SHALL discard undispatched confirmation without a POST.

#### Scenario: A newer build appears before confirmation
- **WHEN** the user opens confirmation for build 42 and an accepted report shows build 43
- **THEN** confirming build 42 cannot dispatch a request for build 43 and requires a new deliberate selection

#### Scenario: Unknown or stale activity
- **WHEN** only an animated color, a missing build number, an error or a cancelled report suggests activity
- **THEN** abort remains unavailable and sends no network request

### Requirement: Send one numbered stop request with existing controller authentication
The client SHALL POST once to the validated job directory followed by the captured decimal build number and /stop, preserving context and encoded names. It SHALL never request lastBuild/stop, term, kill or queue cancellation for this action. Zero build numbers and invalid/foreign resources SHALL fail before networking. Controller API-token authentication and anonymous crumb/cookie preparation SHALL retain existing bounded validation, TLS, timeout, redirect-refusal and no-transport-retry behavior. Job build tokens and cause fields SHALL NOT be sent or mutated. Controller vault failures SHALL prevent dispatch. HTTP 200/202/204 SHALL acknowledge the request; 302/303 SHALL acknowledge only with a single Location header resolving exactly to this job or numbered build directory, without following it. Other responses SHALL remain redacted failures, and POST transport loss SHALL remain uncertain without replay.

#### Scenario: Standard Jenkins redirect response
- **WHEN** a numbered stop POST returns a 302/303 pointing to that job/build directory
- **THEN** the action is acknowledged without following the redirect or making another request

#### Scenario: Lost abort response
- **WHEN** the server receives the abort POST but loses its response
- **THEN** the application reports an uncertain outcome, advises checking Jenkins and never automatically repeats the POST

### Requirement: Share responsive action lifecycle and honest feedback
Run build and abort SHALL share one in-flight action slot, including pending options-mutation guards. Accepted abort work SHALL retain job/controller, operation kind and build number despite later selection or report changes. Pending/result feedback SHALL identify the captured abort target and SHALL NOT label it as a queued build or claim final aborted state. Acceptance SHALL request a fresh monitoring revision without rewriting raw job/tray state. Refresh, cancel-monitoring, hide, options/settings changes and errors SHALL NOT replay or retarget dispatched work. Quit SHALL reject new actions and wait responsively for accepted work; panic SHALL yield a redacted uncertain result. Smoke mode SHALL not issue abort requests.

#### Scenario: Quit while abort is delayed
- **WHEN** an accepted abort request is still running and Quit begins
- **THEN** no additional action starts, the event loop remains responsive and shutdown joins the captured operation once it finishes

#### Scenario: Job removed after dispatch
- **WHEN** selection changes while an abort is running
- **THEN** the original numbered operation finishes without retargeting and its result does not attach to another job/build identity
