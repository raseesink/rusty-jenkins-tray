## Context

See proposal.md for motivation. ConfigStore already validates version-one files and publishes after atomic replacement. Desktop owns accepted reports and session acknowledgements, but native startup discards the store after reading it. The original UI provides a server list beside project choices.

## Goals / Non-Goals

Keep one ConfigStore writer owned by the desktop editor. Draft fields are independent from committed settings. No configuration schema changes, credential operations, network discovery or project selection UI in this cycle; those remain explicit follow-up work.

## Decisions

- Use dirs 6 config_dir plus RustyJenkinsTray/settings.json for the default, retaining explicit --config precedence. Pass resolved paths through a pure resolver for missing-directory/override tests. Reuse OS APIs through the dependency rather than maintain platform environment-variable logic.
- Add a dedicated egui Settings page with a narrow server list, labeled form and removal confirmation. An editor owns ConfigStore, original identity, draft fields and typed errors. Save/remove returns whether committed settings changed. Small local settings writes stay synchronous; HTTP and vault operations stay on their existing worker.
- After a durable mutation, Desktop clones the store configuration, prunes report keys absent from the new selections, re-observes retained rows to preserve unaffected acknowledgement/history, and refreshes under a new worker revision. A closed worker sets the existing latched monitoring failure while leaving the successful save intact.
- Preserve relative selections on relocation through existing Configuration APIs. Never access/copy/delete credentials implicitly; new endpoints resolve only their own vault identities. Credential editing/removal needs a later explicit cross-store lifecycle feature.
- Normal startup retains the opened store and attaches it to Desktop. Smoke mode stays fixture-only, without reading/writing the default settings. Existing adapter unit tests use explicit temporary paths instead of reading actual user settings.
- Test real egui controls using egui_kittest, real persistence/restart/failure paths using temp directories and desktop reconciliation with injected monitor/tray boundaries. Retain combined native coverage; no shipping-source exclusions.

## Risks / Trade-offs

- Local filesystem writes can briefly delay the event thread; no network or secure-store calls are added to UI handlers. Move persistence to a command worker if measured delays justify it.
- Removing a controller retains its secure-store entry until explicit credential management is implemented. The UI does not claim credential deletion, and relocation never forwards credentials.
- Native OS directory resolution is verified locally only on macOS until Windows CI executes; deterministic tests establish resolver policy, not Windows runtime behavior.

## Migration Plan

Version-one JSON remains compatible. Existing --config users keep the same file and selections. Ordinary launches adopt the default file without importing or overwriting any legacy settings. Rollback can use --config with that file.
