## Why

The controller client can cancel an exact queued item, but users cannot perform the original tray application's Cancel queue action from the Rust desktop. Connect that boundary to explicit, revalidated confirmation and the existing responsive action worker.

## What Changes

- Offer keyboard-accessible Cancel queued build on jobs with a usable observed queue ID.
- Capture controller/job/ID in confirmation; reject changed, missing, errored or cancelled observations and failed monitoring without retargeting.
- Share run/abort/options admission and responsive shutdown; retain dispatched operation identity through later selection/report changes.
- Show cancellation-specific progress, acknowledgement, unavailable-item and uncertain/error feedback. Refresh on acknowledgement without fabricating final state.
- Discard undispatched prompts on dismissal, hide, Settings, deselection and Quit.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `jenkins-queue-cancellation`: desktop eligibility, confirmation, shared background lifecycle and honest feedback.

## Impact

Desktop session/widgets and build worker/source adapters, tests, desktop docs and roadmap. Reuses the existing cancellation client and native controller vault; no dependency or configuration changes. Parameter forms, native notification clicks, live Jenkins and Windows runtime proof remain separate work.
