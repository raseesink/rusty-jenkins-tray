## Context

See proposal.md. Original GeneralSettings defaults CheckForUpdates to true; ApplicationUpdateService disables timer work independently of manual checks. Rust configuration version two already supports optional additive delivery/refresh fields; ConfigStore stages and atomically persists mutations. The update service has a single worker and completion-relative timer. Settings changes currently also reconcile alert/report state.

## Goals / Non-Goals

**Goals:** Persist before publishing, suppress automatic work before first tick and isolate this preference from monitoring/alerts.

**Non-Goals:** Trust-input editing, public release provisioning, cancellation of accepted checks, changes to manual admission, downloads or Claim plugin support.

## Decisions

- Add an optional default-true boolean to version-two documents using the existing additive migration convention. Version one uses the same default; unknown fields remain rejected and successful writes include the explicit value.
- Service set_automatic clears scheduled work on disable but retains pending work/results. On enable, schedule immediately only when idle and usable; pending work schedules completion+hour. Apply the configuration value before service.tick and immediately after settings commit. Manual request admission ignores automatic policy.
- Settings checkbox derives its displayed value from committed configuration each frame and reports storage errors separately. Expose an idempotent setter returning whether a commit occurred for meaningful persistence/fault regressions.
- In settings_changed, detect a sole automatic-preference change and publish it without invalidating alerts or reconciling polling. Combined edits retain existing monitoring/notification behavior. About shows automatic enabled/disabled independently of unconfigured/failed check state.

## Risks / Trade-offs

- Disabling does not interrupt an accepted network operation → explain this explicitly; preserve existing bounded cancellation on Quit.
- Older strict executables reject the new optional field → document removal of only that field from a backup before downgrade, as for existing optional fields.
- Settings navigation and same-frame About must not commit departing-page edits → reuse the existing navigation precedence and add a regression.

## Migration Plan

Load older files without writing. Write the explicit field on the next successful edit. No credentials, native registration or release trust changes.
