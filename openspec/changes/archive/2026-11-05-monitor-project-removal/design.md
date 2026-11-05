## Context

See proposal.md for motivation. Original MainForm.removeProjectMenuItem_Click calls ConfigurationService.RemoveProject. Current Settings already writes selection changes through a single ConfigStore and Desktop::settings_changed prunes reports/policy, invalidates alert generations and refreshes with a new opaque revision. ConfigStore remains owned by ControllerSettings even while its page is hidden.

## Goals / Non-Goals

**Goals:** Reuse durable selection/publication behavior for an identity-scoped card action; prove file-before-monitoring ordering, rollback and stale-result rejection.

**Non-Goals:** Remote job deletion, abort/queue cancellation, credential removal or an undo stack. Users can reselect a discovered project in Settings; the reversible action requires no extra confirmation dialog.

## Decisions

- Add ControllerSettings::stop_monitoring(JobKey) that resolves the exact saved controller/path from the store and constructs one existing validated deselection transaction. It does not select a server or modify form/discovery state. Missing targets return false without persisting.
- Add Desktop::stop_monitoring(key, ctx) with typed result and a monitor-visible redacted removal error. It uses the single existing store and calls settings_changed only after an actual successful mutation. Unavailable/quitting cases return false. Storage failure never reaches settings_changed.
- Collect Stop monitoring requests while drawing cards, then execute them outside report iteration before new build requests. Add the action beside acknowledgement controls, with a local-effect tooltip and disabled state when services are unavailable or quitting.
- Preserve recent activity and in-flight BuildActions. Existing report/policy pruning clears the removed target's acknowledgement/history and invalidates queued delivery; accepted external operations cannot be recalled. Preserve explicit worker failure if the post-save refresh cannot be queued.

## Risks / Trade-offs

- [Saved file replacement succeeds but final filesystem sync fails] → retain existing ConfigStore uncertain-disk contract; do not claim a shared disk/runtime transaction on an error.
- [Removal races old polling or a build request] → refresh revision fencing and immutable build targets; do not infer a build cancellation from row removal.
- [Discovery no longer lists the job] → use its saved selection identity, never require a successful discovery first.

## Migration Plan

No schema change. Rollback removes card controls/helper methods; removed choices remain removed until the user selects them again.
