## Why

Users can deselect projects in Settings but cannot stop monitoring directly from a job card, a standard action in the original Jenkins Tray. Add this reversible local action without deleting or modifying Jenkins jobs.

## What Changes

- Add an accessible Stop monitoring button to each monitored card, with a tooltip explaining its local effect.
- Persist deselection for the exact card controller/job before changing monitoring, independently of the Settings controller or unsaved drafts.
- Immediately prune removed report/policy state, invalidate queued alerts and request a fresh polling revision so obsolete results cannot restore the row.
- Show redacted storage failures while retaining the committed row/tray/selection; retain recent activity and finish already-accepted build submissions.

## Capabilities

### New Capabilities

- `monitor-project-removal`: Durable card-level deselection and its desktop lifecycle/error behavior.

### Modified Capabilities

None. Reuse existing selection persistence and settings-publication contracts.

## Impact

ControllerSettings selection command, desktop/card action and error presentation, file/widget/lifecycle tests and docs/screenshots. No new dependencies, configuration schema, Jenkins writes or credential operations. Re-selection remains available through Settings discovery. Windows runtime and live Jenkins verification remain outstanding.
