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
4. **Configuration and selection (persistence and native vault implemented):** multiple servers, add/edit/remove, independent project/bulk selection, clearing and versioned atomic persistence are implemented. Native credential CRUD and authenticated client construction are implemented, with real macOS Keychain round-trip verification. Remaining: server-edit/removal credential lifecycle wiring, explicit legacy migration, OS configuration paths, UI integration and Windows native verification.
5. **Polling and application state (portable policy implemented):** selected-only background refresh, completion-relative 15-second scheduling, cancellation, stale/error state, no overlapping refresh and revision-tagged reports are implemented. Build activity/transition events, filtering and session build/project acknowledgements now provide effective tray state. Remaining: native notification/sound delivery, persisted preferences and desktop state ownership.
6. **Desktop shell and native tray:** select the Rust UI framework based on a working macOS/Windows spike, implement tray icon/animation/menu, open/hide window, startup behavior, exit, notifications/sounds, and native adapter tests.
7. **Main window and settings:** server-grouped modern UI described above, project tooltips/details, server/project settings, notification/general preferences, refresh status and keyboard accessibility; verify rendered UI and real event paths.
8. **Job actions:** project/console browser links, failure-aware double-click, authenticated build triggering with Jenkins CSRF support, build tokens, remove/acknowledge actions; verify request and navigation behavior.
9. **Delivery and operational parity:** logging and diagnostics without secrets, about/version, check for updates at startup/hourly/manually, verified update delivery, macOS app bundle/signing/notarization and Windows installer/signing, real platform smoke tests and CI artifacts.

## Current verification limits

Local macOS validation only until remote CI runs. Jenkins HTTP reads are verified against local fixtures, not a live controller. No runnable desktop window, native tray integration, or Windows runtime verification yet. The overall reimplementation remains incomplete.
