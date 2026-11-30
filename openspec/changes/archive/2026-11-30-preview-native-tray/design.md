## Context

The native application already has in-memory fixture reports, an isolated service setup, and an event-loop clock for production animation. Automated smoke overrides that clock to record every phase even when the OS schedules callbacks unevenly.

## Decisions

Add `--preview-tray` as an explicit fixture mode that runs on the ordinary event-loop clock. Reuse fixture preparation and bypass production settings paths, ownership, credentials, login launch, alert and update services. Reject combinations with configuration or smoke arguments. Retain optional background launch and bundle identity validation. End the session via the existing Quit action.

Use the same result data and icon adapter as automated smoke. Test service isolation, fixture animation over elapsed time, and continued automated smoke independently.

## Risks / Trade-offs

The OS may hide the preview icon in its overflow area. Document where to find it and use Quit through the window when needed. The preview can demonstrate shell display and cadence when observed on the target desktop.
