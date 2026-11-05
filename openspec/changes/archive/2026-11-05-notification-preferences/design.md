## Context

NotificationState already emits typed, deduplicated transition events and advances muted history, but Desktop discards its results and supplies defaults. ConfigStore validates a strict version-one document and publishes after atomic persistence. See proposal.md for motivation.

## Goals / Non-Goals

Persist event filters and expose their effect through bounded in-app activity. Native banners/sounds, permission handling and bundle/installer identity are the next delivery feature. Do not show controls for unimplemented output channels or persist session activity/acknowledgements.

## Decisions

- Add notification settings to Configuration with read-only access and a setter usable in ConfigStore transactions. Give NotificationKind stable snake_case serialized identities and readable shared labels for all eight events.
- Dispatch decoding by a minimal version header, then decode strict version-one or version-two document types. Version one permits only its original fields and defaults notification preferences; version two requires enabled/muted fields with unknown fields/kinds rejected. Serialize only version two. This makes the schema upgrade explicit rather than silently extending the old strict contract.
- Add an immediate-save Settings section labeled for in-app build activity. Work on a candidate clone and publish only after ConfigStore succeeds; show a local preference error and render committed values on the next frame after failure. Keep event choices when master-disabled.
- Use committed settings for accepted report observation and selection reconciliation. A preference-only save updates Desktop configuration/policy without queuing a network refresh. Preserve existing refresh behavior for controller/project changes and explicit refresh requests.
- Retain emitted events in a VecDeque capped at 100 by evicting oldest entries. Render recent entries within the main jobs scroll area so all window sizes can reach them. Clear affects only the deque, preserving policy history. Native delivery will consume the same accepted events in its own later integration.
- Verify real filesystem legacy upgrade/restart/failures and actual widgets. Session tests establish deduplication, acknowledgement/superseded silence, preference rollback, history advancement, ordering and capacity. Keep native-inclusive coverage without source exclusions.

## Risks / Trade-offs

- Older binaries reject version-two files. Version-one input is left unchanged until a successful explicit edit, and rollback requires an older-format copy rather than silently losing preferences.
- Activity can contain controller/job metadata and lives only in memory; it is bounded and is not written to settings or logs.
- Native alert APIs have identity/permission requirements. In-app recording does not establish native delivery; track that evidence separately in the next cycle.

## Migration Plan

Open version-one files read-only with defaults. On the first successful mutation, atomically replace with version two, retaining servers/selections and the effective preferences. Invalid inputs or failed persistence leave the current memory state and existing input bytes under the existing store contract.
