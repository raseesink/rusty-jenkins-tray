## Context

See proposal.md. Original TrayNotifier.UpdateIcon mirrors its exact tray frame when enabled; MainForm resets the static icon when disabled. JSON defaults false, while the older properties loader defaults true. The Rust shared tray renderer already provides 32x32 RGBA frames. Desktop tick caches native tray updates; settings_changed has a local-only reconciliation path. Import currently emits a WindowIcon compatibility notice instead of retaining the field.

## Goals / Non-Goals

**Goals:** Preserve original preference semantics and reuse the existing renderer via native window viewport commands without coupling window updates to tray success.

**Non-Goals:** macOS Dock mutation, Windows taskbar overlay APIs, notification activation, polling/alert policy changes or publisher-verification gate changes.

## Decisions

- Add default-false `status_window_icon` to Configuration and version-two Document with serde default. Version-one remains unchanged and defaults false. Preserve it in explicit preference merging and serialize only through existing atomic ConfigStore writes.
- Add a Presentation control beside display names using the existing save/error lifecycle. Extend local-only reconciliation so committed icon edits do not trigger monitoring or alert invalidation. Saved state changes take effect on the next tick.
- Keep a separate window-icon cache with an uninitialized state distinct from the disabled/default state. Use effective status and the same discrete animation phase as the tray. Emit egui ViewportCommand::Icon with shared RGBA data, or None to restore platform default. Do not reuse last_frame, since a failed tray must not suppress window updates. Avoid rendering pixels for unchanged frames and avoid icon work after Quit.
- Preserve JSON/properties candidate booleans using the shared decoder. Remove WindowIcon notice and its obsolete UI text; disclose the supported value in preview. Keep all other migration notices and the explicit preference-replacement boundary.
- winit/egui handles native window presentation. macOS does not use the window icon as its Dock icon; the control explains that it applies where supported. Real macOS smoke validates accepted commands/lifecycle, not visible Windows taskbar pixels. Windows runtime presentation remains an explicitly recorded verification limit.

## Risks / Trade-offs

- One cache suppresses another adapter → separate window/tray caches and tray-failure regression.
- Preference edit disturbs monitoring → local-only reconciliation tests retain report/history, acknowledgements, revisions and alert admission.
- Legacy default differs from current Rust default → test both source formats and preview/replacement behavior explicitly.
- OS ignores native icon commands → document support limits and do not infer visible icon evidence from viewport-command assertions.

## Migration Plan

No eager rewrite or schema-version bump. Implement failing persistence/UI/desktop/import tests first, then run strict full/native coverage and review. Sync/archive this change independently of the still-open publisher verification change.
