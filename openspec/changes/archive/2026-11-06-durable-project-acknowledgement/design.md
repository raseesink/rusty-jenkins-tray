## Context

See proposal.md for motivation. ConfigStore already stages atomic updates; Desktop currently calls NotificationState directly for acknowledgements. Selection is a relative-path map inside ServerSettings and controller edits clone that record. Existing JSON import intentionally discards legacy acknowledgement flags.

## Goals / Non-Goals

**Goals:** Preserve current selection APIs, history and temporary build acknowledgement while adding durable project policy to normal desktop use. Reuse the single settings writer, including its import suspension guard.

**Non-Goals:** Legacy acknowledgement restoration, Claim integration, changing delivery or completion classification, and requiring storage in fixture/embedded hosts.

## Decisions

- Add a private relative-path acknowledgement set to ServerSettings with configuration accessors keyed by JobKey. Encode a default-false boolean on each selection in existing version two. This keeps selected paths and saved policy in one atomic document without replacing the public selection map or adding sidecar synchronization.
- Prune acknowledgements only after valid selection transactions succeed; controller relocation carries the set with selections. Configuration setters validate controller and selection identity and do not accept orphan flags.
- Synchronize the policy's project set from configuration before report observation and after persisted actions. This must not reset build history or temporary build acknowledgement. Controlled hosts without settings retain their existing session actions.
- Give Desktop a save-before-apply action boundary. Settings failure records an error without clearing build acknowledgement, alert backlog or effective project state. Successful local changes invalidate alerts and update tray policy without a refresh. Rendering exposes saved acknowledgement even while stale, so clearing is always available.
- Do not add an import restoration switch here: an acknowledgement can suppress future failures, so legacy flags remain discarded as currently documented. Update the notice wording to avoid claiming all acknowledgement is session-only.

## Risks / Trade-offs

- Saved suppression can be forgotten → display a saved cue beside the clear action; errors/cancellation remain visible and raw snapshots are untouched.
- Schema readers from older app builds reject new fields → existing installations load without rewriting and all writes use the current version-two schema; document backward-reader limits.
- Two sources of policy state drift → synchronize on every desktop settings change and before each new observation, with restart, stale, removal and no-refresh regressions.

## Migration Plan

Old documents load false without any rewrite. New acknowledgements persist only on successful explicit actions. Rollback to an older executable requires removing the added acknowledgement fields from an exported settings copy; never automatically rewrite a user's configuration for rollback.
