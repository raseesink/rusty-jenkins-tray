# Reimplementation roadmap

## Reference findings

Examined the local `../jenkins-tray`, the [upstream README](https://github.com/zionyx/jenkins-tray), and both images in `resources/` (`JenkinsTray_MainWindow.png`, `JenkinsTray_Settings.png`).

The original main window is a dense server-grouped table with build health, summary, last build/success/failure, context actions, toolbar, and refresh timestamp. Settings uses a server list beside a checkable project list. `Entities/BuildStatus.cs` defines result ordering; `UI/TrayNotifier.cs` combines the worst status with independent activity and applies acknowledgement policy. The README specifies a 15-second delay after each refresh completes, rather than overlapping requests on a fixed timer.

## UI direction

Preserve fast scanning and server grouping. Use clearer spacing, typography, light/dark themes, subtle separators, searchable jobs, compact status badges with text as well as color, and accessible keyboard actions. Keep last-build details visible and fuller diagnostics in a detail panel. Settings retains the recognizable server/project split. Native tray health colors are green (success), yellow (unstable), red (failed), gray (unknown/indeterminate/disabled/aborted), with activity animation retaining result color.

## Cycles

Every cycle includes explore/propose/commit, apply via TDD/commit, review/fix, sync/archive/commit, and reassessment. Maintain 100% production-source line/function/region coverage as the project grows; do not exempt native adapters to make the number pass. Native runtime behavior also needs platform smoke tests.

1. **Status core (implemented and reviewed):** parse results, combine severity and activity, establish quality gates.
2. **Tray presentation (implemented and reviewed):** map each domain status to color, accessible tooltip, and deterministic animation frames; test mappings and activity timing before the native adapter.
3. **Jenkins client (reads and discovery implemented):** HTTP/API boundary with token authentication, timeouts/errors, context/origin validation, typed build snapshots and bounded recursive folder/multibranch/organization discovery are implemented and tested with real loopback HTTP fixtures. Remaining: causes/culprits and richer build detail, live-controller/platform verification.
4. **Configuration and selection (persistence and native vault implemented):** multiple servers, add/edit/remove, independent project/bulk selection, clearing and versioned atomic persistence are implemented. Native credential CRUD and authenticated client construction are implemented, with real macOS Keychain round-trip verification. The desktop now retains a store at the standard OS configuration path (or --config override) and provides server add/edit/confirmed removal. Settings now provides background credential presence/save/confirmed forget with protected drafts and explicit address-scoped retention on endpoint edits/removal. Remaining: explicit legacy migration and Windows native verification. Project selection now supports background discovery, search, retained missing choices, individual/visible-batch selection and clear-all.
5. **Polling and application state (portable policy implemented):** selected-only background refresh, completion-relative 15-second scheduling, cancellation, stale/error state, no overlapping refresh and revision-tagged reports are implemented. Build activity/transition events, filtering and session build/project acknowledgements now provide effective tray state. The desktop now persists master/per-event recording preferences and retains a bounded recent-activity view. Remaining: native notification/sound delivery and its preferences/permission handling.
6. **Desktop shell and native tray (initial shell implemented):** eframe/egui with tray-icon now provides a runnable window, native icon/animation/menu, open/hide/close-to-tray and cooperative exit. Real macOS smoke exercises status frames, hide/reopen and shutdown. Remaining: Windows runtime proof, login/startup behavior, native notifications/sounds and release packaging. A signed macOS development bundle now passes real runtime and ZIP round-trip smoke.
7. **Main window and settings (initial monitor view implemented):** grouped searchable job cards, raw status/build/error detail, light/dark themes, refresh/cancel and acknowledgement controls are wired and widget-tested. Remaining: fuller build details/tooltips, native notification/sound preferences, general preferences and expanded keyboard accessibility.
8. **Job actions (navigation and standard build submission implemented):** project/observed-build console buttons and failure/building-aware title double-click now request the default browser with validated destinations. Authenticated background Run build with API-token/anonymous CSRF handling is also implemented. Remaining: per-project build tokens/cause, parameter forms, direct row removal and live-controller verification.
9. **Delivery and operational parity:** logging and diagnostics without secrets, about/version, check for updates at startup/hourly/manually, verified update delivery, macOS release signing/notarization and Windows installer/signing, real platform smoke tests and CI artifacts.

## Current verification limits

Local macOS validation only until remote CI runs. Jenkins HTTP reads are verified against local fixtures, not a live controller. Native window/tray smoke and app-only screenshots are verified locally; Windows runtime and remaining application parity are still outstanding. The overall reimplementation remains incomplete.

## Next cycle assessment

The standard Run build action now closes the next original main-window workflow gap: background vault-backed submission, anonymous crumb sessions, no automatic replay and responsive shutdown are implemented. Next prioritize native notification delivery and permission/preferences handling, since recorded transitions still never alert users while the window is hidden. Per-project build tokens/cause and fuller build details remain parity work. Windows runtime/package proof, login/startup behavior, diagnostics/updates and release signing/notarization remain major delivery gaps.
