# Reimplementation roadmap

## Reference findings

Examined the local `../jenkins-tray`, the [upstream README](https://github.com/zionyx/jenkins-tray), and both images in `resources/` (`JenkinsTray_MainWindow.png`, `JenkinsTray_Settings.png`).

The original main window is a dense server-grouped table with build health, summary, last build/success/failure, context actions, toolbar, and refresh timestamp. Settings uses a server list beside a checkable project list. `Entities/BuildStatus.cs` defines result ordering; `UI/TrayNotifier.cs` combines the worst status with independent activity and applies acknowledgement policy. The README specifies a 15-second delay after each refresh completes, rather than overlapping requests on a fixed timer.

## UI direction

Preserve fast scanning and server grouping. Use clearer spacing, typography, light/dark themes, subtle separators, searchable jobs, compact status badges with text as well as color, and accessible keyboard actions. Keep last-build details visible and fuller diagnostics in a detail panel. Settings retains the recognizable server/project split. Native tray health colors are green (success), yellow (unstable), red (failed), gray (unknown/indeterminate/disabled/aborted), with activity animation retaining result color.

## Explicit scope exclusions

Jenkins **Claim plugin integration is not required** (user decision, 2026-11-06). Do not reimplement claim/unclaim requests, claim ownership/reason details, claim-specific UI or the original `integrateWithClaimPlugin` preference. Its absence is not a parity gap or a blocker for completion. Standard build causes/culprits and local failure acknowledgement remain in scope and are independent of Claim plugin support. Any future plugin-specific work must respect this exclusion.

## Cycles

Every cycle includes explore/propose/commit, apply via TDD/commit, review/fix, sync/archive/commit, and reassessment. Maintain 100% production-source line/function/region coverage as the project grows; do not exempt native adapters to make the number pass. Native runtime behavior also needs platform smoke tests.

1. **Status core (implemented and reviewed):** parse results, combine severity and activity, establish quality gates.
2. **Tray presentation (implemented and reviewed):** map each domain status to color, accessible tooltip, and deterministic animation frames; test mappings and activity timing before the native adapter.
3. **Jenkins client (reads and discovery implemented):** HTTP/API boundary with token authentication, timeouts/errors, context/origin validation, typed build snapshots and bounded recursive folder/multibranch/organization discovery are implemented and tested with real loopback HTTP fixtures. Last-build causes/culprits and readable history/timing/description details are now implemented. Remaining: live-controller/platform verification and optional plugin-specific metadata.
4. **Configuration and selection (persistence and native vault implemented):** multiple servers, add/edit/remove, independent project/bulk selection, clearing and versioned atomic persistence are implemented. Native credential CRUD and authenticated client construction are implemented, with real macOS Keychain round-trip verification. The desktop now retains a store at the standard OS configuration path (or --config override) and provides server add/edit/confirmed removal. Settings now provides background credential presence/save/confirmed forget with protected drafts and explicit address-scoped retention on endpoint edits/removal. Explicit original JSON import is now implemented; JSON and older properties import are implemented; Windows native verification remains open. Project selection now supports background discovery, search, retained missing choices, individual/visible-batch selection and clear-all.
5. **Polling and application state (portable policy implemented):** selected-only background refresh, completion-relative configurable scheduling (15 seconds by default), cancellation, stale/error state, no overlapping refresh and revision-tagged reports are implemented. Build activity/transition events, filtering and session build/project acknowledgements now provide effective tray state. The desktop now persists master/per-event recording preferences and retains a bounded recent-activity view. Opt-in native alerts/default sounds, durable delivery preferences and explicit permission controls are now implemented. Remaining: positive OS presentation and Windows runtime verification, and notification click/relaunch actions.
6. **Desktop shell and native tray (initial shell implemented):** eframe/egui with tray-icon now provides a runnable window, native icon/animation/menu, open/hide/close-to-tray and cooperative exit. Real macOS smoke exercises status frames, hide/reopen and shutdown. Background startup and per-settings OS ownership now prevent duplicate cooperating sessions. Explicit per-user login registration controls now use the captured app/settings identity, conservative replacement and a background worker. Remaining: Windows runtime/login-session proof, verified native notification presentation and release packaging. A signed macOS development bundle now passes real runtime and ZIP round-trip smoke.
7. **Main window and settings (initial monitor view implemented):** grouped searchable job cards, raw status/build/error detail, light/dark themes, refresh/cancel and acknowledgement controls are wired and widget-tested. Build history rows, expandable timing/provenance details, status tooltips and a durable refresh interval are implemented. Remaining: notification click actions, general preferences and expanded keyboard accessibility.
8. **Job actions (navigation and standard build submission implemented):** project/observed-build console buttons and failure/building-aware title double-click now request the default browser with validated destinations. Authenticated background Run build with API-token/anonymous CSRF handling and durable card-level Stop monitoring are also implemented. Per-project build token/cause editing and submission are now implemented with a separate native vault namespace and background command lifecycle. Observed numbered build abort and observed queue cancellation with confirmation share one background action slot. Recognized parameterized jobs open Jenkins’ build form in the browser.
9. **Delivery and operational parity:** About/package version and bounded, count-only session support reports are implemented. Bounded fixed-category startup lifecycle diagnostics are implemented. Background startup/hourly/manual checks and a durable automatic-check preference are implemented for explicitly configured builds. Remaining: publisher feed/key provisioning, broader service error categories, verified update delivery, macOS release signing/notarization and Windows installer/signing, real platform smoke tests and CI artifacts. The Windows x64 portable ZIP and static-CRT release build pass hosted extraction and native smoke before upload.

## Current verification limits

The local macOS suite, native desktop and vault tests, and strict 100% production line, function and region coverage pass. Hosted revisions `ca2dc3d` and `d95561e` passed Windows and macOS coverage, native tests and development packaging, including runtime smoke of the extracted Windows ZIP. Hosted real Jenkins core actions, plugin hierarchy discovery and scoped permission loss/recovery passed on both platforms at `6147c54`. Actual login sessions, positive notification presentation and activation, and public signed delivery remain open.

## Next cycle assessment

**User-prioritized font readability cycle completed (2026-11-06).** Embedded Source Sans 3 Regular/Semibold now provides 16-point body text, 14-point secondary text and real heading/button weight. The font notice is available in About. Both themes and minimum-window keyboard/navigation regressions pass; actual native macOS captures are retained. The complete gate reports 100% production line/function/region coverage. See `docs/reviews/readable-desktop-typography.md`.

**Legacy decoding prerequisite completed (2026-11-06).** The portable decoder prepares a validated candidate from the original JSON `jenkins.configuration`, including BOM/defaults, selected URLs/known leaf names, supported preferences and protected controller/build credentials. It reports compatibility differences, rejects whole invalid/oversized documents and performs no persistence or OS/network actions. Review fixes cover repaired endpoints, reload-invalid relative references, large-batch cost and sound-only delivery differences. See `docs/legacy-import.md` and `docs/reviews/legacy-configuration-decoder.md`.

**Explicit original JSON import completed (2026-11-06).** Settings now performs bounded background inspection, previews controllers/project counts and compatibility notices, and confirms additive settings/native-secret persistence. Existing endpoints reject the transaction, existing vault entries are retained behind a shared cooperating mutation gate, and preference replacement is optional. Partial effects and uncertain outcomes are explicit; accepted writes finish during shutdown. Real minimum-size keyboard widgets, cross-process gate fixtures, native macOS captures and the complete 100% line/function/region/native smoke gate pass. See `docs/reviews/desktop-legacy-import.md`.

**Friendly project display names completed (2026-11-06).** Snapshot reads now retain optional displayName and Settings offers a durable default-off Presentation preference. Friendly leaves keep folder context and a visible raw path; fallback/search and exactly colliding titles retain stable action identities. Pure name/update-check edits preserve reports, acknowledgements, activity, alerts, polling revisions and pending builds. Legacy JSON import now supports the flag through explicit preference replacement. Keyboard/minimum-size checks, actual native macOS light/dark captures and the full 100% line/function/region/native smoke gate pass. See `docs/reviews/friendly-project-display-names.md`.

**Original properties import completed (2026-11-06).** The importer now offers explicit Original JSON/Legacy properties selection. A bounded adapter preserves bracket-indexed groups, first-equals/literal values, original booleans/defaults, Base64 credentials and last-definition-wins behavior. Repeated/unused fields get count-only notices; source preference values are visible before opt-in replacement. Source files and existing native entries are preserved by the shared commit workflow. Keyboard/minimum-window/format-lifecycle tests, actual native captures and the full 100% production line/function/region/native macOS gate pass. See `docs/reviews/legacy-properties-import.md`. The adapter supports the original writer's UTF-8/BOM format, without arbitrary encoding guessing.

**Durable project acknowledgement completed (2026-11-06).** Normal desktop actions save before changing suppression, restore before observations, retain saved cues/clear while stale and preserve history and temporary build acknowledgement. Deselect/remove discards policy; controller edits preserve it. Failed/suspended saves retain settings, effective policy and queued alerts. The full native macOS suite and aggregate 100% production coverage pass. See `docs/reviews/durable-project-acknowledgement.md`.

**Desktop keyboard access completed (2026-11-06).** F5 and Command/Ctrl+R share direct refresh admission; Command/Ctrl+F focuses search and Escape clears focused search. Repeat/extra-modifier rejection, both platform modifier representations, same-frame navigation and job-dialog precedence, minimum-window light/dark focus tests and native captures pass. Review preserved enabled button refresh while dialogs own shortcuts. The full suite/native smoke and aggregate 100% production coverage pass. See `docs/reviews/desktop-keyboard-access.md`.

**Native tray navigation completed (2026-11-06).** Settings and About now reveal/focus the existing session directly from the native menu and share guarded button navigation. Active/uncertain imports remain visible; accepted builds/credential saves continue; ordinary navigation clears sensitive drafts and unsent dialogs. Raw same-frame regressions verify monitor action/acknowledgement suppression while preserving explicit Quit/Hide. Native menu creation/event decoding, light/dark page captures, full suite/native smoke and aggregate 100% production coverage pass. See `docs/reviews/native-tray-navigation.md`.

**Disposable real Jenkins core acceptance completed (2026-11-06).** A pinned/digest-verified Jenkins LTS 2.580.2 and local Temurin 25.0.5+8 run in an owned temporary loopback `/rjt/` controller. Actual anonymous/API-token discovery/reads, CSRF/session negative controls and submission, successful/failed completion metadata, selected polling/cancellation, numbered abort and observed-ID queue cancellation pass on macOS arm64. Review adds active-build assertion-unwind cleanup proof for the owned child/process group, listener and home. No application client change was required; history assertions wait for Jenkins publication. Default tests do not launch/download Jenkins. A manual macOS/Windows workflow is configured but has not executed remotely. Full suite/native smoke and 100% production coverage pass. See `docs/live-jenkins.md` and `docs/reviews/live-jenkins-acceptance.md`.

**Plugin-backed discovery acceptance completed (2026-11-06).** On macOS arm64, the owned Jenkins 2.580.2 profile verifies sixteen pinned active plugins and real nested/empty Folder, OrganizationFolder, WorkflowMultiBranchProject and factory-created branch objects. Anonymous/API-token discovery returns the complete ten-leaf/eighteen-resource fixture and preserves distinct slash/literal-percent/Unicode-space-plus URLs, snapshots/friendly labels and saved/reloaded selected polling. Review adds verified temporary staging, unlisted/source-change regressions and deeper cancellation; core-only acceptance remains independent. Actual SCM indexing/checkout is not claimed. The complete native/full gate and 100% production coverage pass. See `docs/reviews/plugin-discovery-acceptance.md` and `docs/live-jenkins.md`.

**Live permission and stale-observation boundaries completed (2026-11-07).** Real scoped read/build permissions establish filtered inventories, denied writes without side effects and retained saved-job stale/recovery behavior. The queue follow-up establishes cancellation permission rejection and replacement-ID protection. See the two cycle reviews. Actual SCM scanning/checkout, broader versions, login/alert presentation, notification activation and signed public delivery remain open; current Windows runtime evidence is recorded below. Windows runner/repository information has been requested asynchronously; no connected Windows execution evidence is currently available.

Observed numbered build abort is now implemented and reviewed: healthy/latest running observations, explicit numbered confirmation, one-shot authenticated/anonymous-CSRF POST, strict redirect acknowledgement, captured pending/result identity and responsive shutdown. Native fixture-window and macOS smoke evidence are recorded; actual interruption on live Jenkins and Windows runtime are not established by fixtures.

Queue identity reads are now implemented and reviewed: snapshots request and retain optional exact unsigned queue IDs without altering stuck state, build health or history. Zero is retained as observation only; malformed IDs fail explicitly. Read-client regressions and the full macOS coverage gate pass (see `docs/reviews/observed-queue-identity.md`).

The queue cancellation client now posts once to the controller-context queue/cancelItem endpoint using an exact positive signed-64-bit ID. Only 204 acknowledges cancellation; 404 remains an explicit unavailable/unreadable failure, and other statuses/redirects and uncertain transport outcomes never imply success or trigger replay. Read-side unsigned identity fidelity remains unchanged.

Desktop queue cancellation is now implemented: healthy selected observations, supported captured IDs, revalidated keyboard confirmation, shared run/abort/options admission, exact-ID feedback and responsive shutdown. Cancellation acknowledgement requests a fresh report without rewriting raw state; 404 remains unavailable/unreadable rather than success. A native fixture confirmation and macOS smoke provide local presentation evidence; actual Jenkins effects and Windows runtime remain unverified.

The launch-at-login runtime prerequisite now provides `--background`, OS-backed per-settings ownership before services, clean duplicate background exits and explicit duplicate interactive feedback. Real child-process tests verify contention and recovery after abrupt exit; native fixture smoke verifies initial hidden startup and tray reopen. Registration is not performed by launching this development checkout.

Login-launch controls now provide explicit inspection, enable/disable and confirmed replacement for recognized prior registrations, with bounded macOS LaunchAgent and current-user Windows Run storage. Mutations compare the captured value under a shared gate and verify readback. UI state describes configured storage rather than promising OS permission or actual login execution. Native macOS plist parsing and a real fixture settings window supplement file/worker/widget tests. No real user login entry was changed by the agent; actual login-session and Windows execution remain unverified.

About/package version and bounded session diagnostics are now implemented and reviewed. Explicit support copying exposes only fixed operational events and aggregate configuration counts. Same-frame navigation takes precedence over new build/settings actions, while accepted workers continue. The report is memory-only and does not cover startup/crash persistence or all service errors.

Persistent startup diagnostics now retain bounded fixed lifecycle records beside resolved settings, with incomplete-session evidence, strict sanitization, atomic replacement and nonfatal storage errors. The clipboard support report remains memory-only. See `docs/reviews/persistent-startup-diagnostics.md` for evidence and limitations.

User-prioritized next cycles (2026-11-06):
1. **Clipboard fix completed:** Enabled the missing eframe native clipboard feature. The macOS external clipboard adapter-to-URL-field regression failed before and passes after correction; portable field and normal-graph tests pass. Full coverage remains 100%. Physical Command+V automation is unavailable because macOS denied System Events access; Windows runtime proof remains open. See `docs/reviews/native-server-url-paste.md`.
2. **Save/restart investigation and context completed:** Process-separated desktop Save server → Quit → reload tests pass for isolated default and explicit targets, even after changing working directory. No storage failure was reproduced; yesterday's real default macOS file contained one saved server with zero selected projects. A failing regression identified that the monitor hid such servers. Saved unmonitored servers now retain name/address and project-selection guidance independently of reports/search. Review preserved monitored-action priority, and the complete 100% coverage/native macOS smoke gate passes. See `docs/reviews/saved-server-restart-context.md`. The physical native repo-run input scenario remains unautomated because macOS denied System Events access; do not claim its original cause is established.

Signed release metadata validation is now implemented: bounded exact-byte Ed25519 authentication with an application-specific prefix and explicit out-of-band public key; strict product/channel/schema/freshness, SemVer precedence and every declared platform artifact are validated before returning immutable newer-release metadata. Unknown/ambiguous data and repaired URL text fail explicitly. No publisher key, endpoint or update service is provisioned. See `docs/updates.md` and `docs/reviews/signed-release-metadata.md`.

Verified archive staging is now implemented: real signed metadata drives fixed-buffer streaming with an exact size/SHA-256 requirement and size-plus-one overflow probe, validity/cancellation checks and synchronized publication without replacing existing files/directories/symlinks. Failure/final-check race regressions verify ordinary cleanup; the complete 100% coverage/native macOS gate passes. No HTTP, archive interpretation, installation or actual update service is wired. See `docs/reviews/verified-artifact-staging.md`.

Bounded HTTPS update transport is implemented: a dedicated strict client fetches authenticated metadata/signatures and streams verified artifacts, with identity encoding, no Jenkins credentials/cookies/proxies/retries, shared network budgets and bounded approved-origin CDN redirects. Real local TLS regressions verify trust/hostname failures, body/status/encoding bounds, shared deadlines, byte publication and cleanup. No production feed/key or desktop update service is configured. See `docs/reviews/bounded-update-transport.md`.

User-prioritized visual cycle (2026-11-06): the tagline is removed, title/status share a compact header, and padded outlined buttons plus teal primary Refresh establish hierarchy. Warm stone light surfaces and slate dark surfaces separate job cards from the page. Actual native light/dark captures are retained in docs/screenshots; keyboard and narrow-window controls and palette contrast are regression-tested. See docs/reviews/compact-desktop-visuals.md for final verification and limits.

Background startup/hourly/manual update checks are now implemented with one owned worker, completion-relative scheduling, responsive cancellation/shutdown and explicit About results. Build-time pinned trust inputs are supported; this checkout remains explicitly unconfigured because no publisher feed/key is provisioned. See docs/reviews/background-update-checks.md. Next, provision the release trust root/endpoint and connect explicit verified delivery to the existing staging API. Publisher key rotation/revocation, renewed manifest freshness, OS release signing and installation remain required. The legacy upstream version.properties is not a compatible Rust update source.

Automatic update preferences are now implemented and reviewed: older settings default to enabled without rewriting; the checkbox persists before applying policy, manual requests remain available, and preference-only edits preserve Jenkins polling/alerts/acknowledgements. See docs/reviews/automatic-update-preference.md. The user-prioritized font readability cycle is now complete; see its review below the cycle assessment.

Per-project tokens/cause, durable removal and refresh preferences are complete. Parameter forms, actual login-session verification, updates, broader service diagnostics, notification click actions and release signing/installer delivery remain open. Windows packaging and extracted-artifact CI gates are configured. Local Windows runtime, native vault and extracted development ZIP now pass; visible alerts, remote CI and live-controller parity remain required. An origin remote is connected.

## Remaining work

The scoped queue follow-up now proves readable/non-cancellable 422, hidden-item
404, observed authorized removal and cached retired-ID 500 on the pinned real
controller. Review verifies that an old ID cannot remove replacement work for the
same job. See `docs/reviews/scoped-queue-cancellation-acceptance.md`.

1. **Platform evidence:** Windows foreground/background native tray/window smoke, disposable credential persistence, full suite, strict coverage and extracted static-CRT development ZIP verification now pass. Current macOS full/native gates and library-prepared bundle smoke also pass. Run configured remote CI. Exercise actual login sessions on both platforms and positive notification presentation/click behavior; fixture registration and smoke captures do not establish these outcomes. See `docs/reviews/private-package-preparation.md`.
2. **Live Jenkins evidence:** Core reads/discovery, polling/cancellation, CSRF/session behavior and run/abort/queue actions now pass against real Jenkins LTS 2.580.2 on macOS. Real pinned folder/multibranch/organization API traversal and encoded branch identities also pass through factory-seeded plugin jobs. Scoped Matrix Authorization now verifies filtered inventories, denied writes without side effects and saved-job stale/recovery under permission changes; see `docs/reviews/live-permission-acceptance.md`. Hosted macOS and Windows execution of these three fixture profiles now passes in run 42980157450 at `6147c54`. Verify SCM scanning/checkout and broader supported versions/permission schemes separately. HTTP fixtures remain necessary for malformed/timeout/no-replay cases and are not a substitute for those remaining live scenarios.
3. **Operational parity:** Extend fixed diagnostic categories to broader service failures if needed; bounded persistent startup lifecycle evidence is implemented. Explicit About archive download connects authenticated offers to owned background HTTPS transfer and verified non-replacing publication. Offline package inspection now revalidates a private snapshot, checks bounded ZIP paths/data and matches both macOS/Windows package identity/version/architecture. Owned private preparation now writes and validates each app from the same signed snapshot, with normalized permissions and cleanup. Next connect native publisher verification and explicit installation. Provision the release root/endpoint and key lifecycle for public rollout. About and in-memory support copying are complete.
4. **Distribution:** Complete macOS release signing/notarization and public artifacts, Windows installer/signing and actual extracted-artifact CI execution. Existing signed macOS development-bundle smoke and portable ZIP tooling are prerequisites. This checkout has an origin remote; the Windows host has the pinned Rust/MSVC toolchain. The local static-CRT Windows release build and extracted development ZIP smoke completed successfully; remote CI results and public released artifacts remain unverified.
5. **Migration and interactions:** Explicit original JSON import is implemented. Durable project acknowledgement is implemented. Add notification click/relaunch actions and further keyboard/accessibility polish. Parameterized-build forms and plugin-specific metadata remain tracked enhancements; validate their scope separately from the original basic Run build behavior.

Continue using the same TDD/OpenSpec/commit/review/sync/archive cycle. Preserve 100% measured production line/function/region coverage and document what still requires real platform or controller evidence.

**Private package preparation finalized (2026-11-07):** the macOS producer smoke verifies exact prepared app bytes, development signature, launch from an unrelated directory and owner-drop cleanup. Both platform full/native gates and strict production coverage pass; see `docs/reviews/private-package-preparation.md`. Next delivery cycle: native publisher verification with an explicitly pinned identity before any installation. Public signing credentials/feed/key lifecycle, installation and notification activation remain open; development signatures are not publisher approval.

**Native publisher verification in progress (2026-11-07):** consuming private ownership, independent Developer ID team/certificate SHA-256 pins, bounded native-tool lifetime and macOS/Windows verification adapters are implemented. Reviewed macOS full/native smoke and strict 100% production line/function/region coverage pass. Actual ad-hoc and tampered prepared apps are rejected. Windows source modules cross-compile with strict Clippy, but this new source still needs Windows PowerShell 5.1 execution and full/native coverage on Windows. Both platforms need positive independently pinned publisher-signed release fixtures. No release trust is configured and installation remains unimplemented. See `docs/reviews/native-package-publisher-verification.md`; keep the change active until those gates pass.

**Optional status window icon completed (2026-11-07):** Settings now saves the original window-icon preference, migration preserves JSON/properties defaults and previews the choice, and native window commands mirror effective tray health/activity with independent caching and default restoration. Icon-only edits retain monitoring and queued alerts. Full macOS/native smoke and strict production coverage pass at 100% lines/functions/regions. The installed macOS backend ignores window icons; this does not change Dock identity. Windows visible window/taskbar proof remains open. See `docs/reviews/status-window-icon-preference.md`.

Next assessment: prioritize the current Windows native publisher/runtime/coverage gates and actual signed fixtures before update installation or public release. Remaining independent interaction work includes notification activation and durable appearance choices; neither should be counted as completed by tray/window command tests. Actual login sessions, visible alerts and live Windows Jenkins acceptance still need their own platform evidence. Preserve the publisher change and its pending tasks while continuing independent OpenSpec cycles.

**Hosted verification investigation completed (2026-11-08):** authenticated inspection of terminal [run 42392834786](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/42392834786) at `959010f2733eeb07818401cfd43ec1e574e30898` confirms ordinary suites, strict Clippy and disposable vault checks pass on both platforms. Both native coverage gates fail; packaging is skipped. Windows probe establishes missing OpenGL 2.0+ support in the hosted environment. macOS prepared-bundle smoke passes while loose smokes fail. The causal smoke-sequencer fix is a separate cycle; Windows renderer compatibility needs a separate production proposal. This completes the diagnostic investigation, not hosted platform acceptance or publisher verification. See `docs/reviews/hosted-platform-verification.md`.

**Native smoke review completed locally (2026-11-08):** revision `3e919f6603bdd447730e4b8ff0f050737bee7e2e` passes the full macOS/native suite and strict 100% production lines/functions/regions. Logical stages preserve every required bit; review prevents initial background state and watchdog shutdown from fabricating Hide/Open evidence. Automatic approval review rejected submission to the existing GitHub verification branch; no new run was created, so the final handoff/archive task remains open. See `docs/reviews/evidence-driven-native-smoke.md`. Next production cycle should address the observed Windows OpenGL initialization limitation with an explicitly specified renderer policy and actual Windows native/package/coverage evidence, preserving current native checks and all outstanding publisher/login/notification requirements.

**Windows renderer implementation reviewed locally (2026-11-08):** `7a2026a` selects Wgpu on Windows and retains macOS Glow through a shared shipping/probe policy. Launch-mode and failed-initialization ownership regressions pass. Full macOS/native smoke and strict 100% production lines/functions/regions pass; the macOS dependency graph excludes Wgpu. Windows cross-check stops at the unavailable MinGW C compiler, and actual Windows native/full coverage/extracted-package gates remain open. No new hosted submission occurred after the export rejection. Keep the renderer delta active until actual Windows evidence permits sync/archive. See `docs/reviews/windows-native-renderer.md`.

**Durable desktop theme completed (2026-11-08):** the monitor checkbox now saves before changing its palette and restores light/dark mode from settings on restart. Older files keep the light default without rewrite; legacy preference import preserves the local theme. Save failures and import-suspended writes keep the committed palette with a retryable error. Review covers returning a session override to an already-saved theme without writing, minimum-size keyboard access, reopened-file initial rendering, held alert delivery and pending-build preservation. Full macOS/native gates and strict 100% production lines/functions/regions pass. See `docs/reviews/durable-desktop-theme.md`.

Next assessment: actual Windows Wgpu/full-coverage/extracted-package execution remains the priority once the pending GitHub export approval is resolved. Keep native-smoke and publisher changes open with their actual evidence requirements. Independent remaining interaction work is notification activation/relaunch and further accessibility polish; theme persistence does not establish those behaviors. Release signing/installer/update installation, positive publisher fixtures and real login sessions remain unfinished. Continue the explore/propose/TDD/review/sync/archive cycle without substituting local tests for those OS outcomes.

**Complete Windows source checks completed (2026-11-08):** a verified workspace-local llvm-mingw 20261104 compiler removes the earlier AWS-LC missing-compiler prerequisite. The full actual project at `e93e8694c55a43d4e3499431b658b4e03a56dd99` passes locked all-target/all-feature Windows GNU cargo check and strict Clippy, including Windows renderer, native publisher and alert test source. No production changes or source export were needed. This supersedes the missing-compiler limitation only; no Windows test executed and MSVC/native/coverage/extracted-package gates remain open. See `docs/windows-cross-check.md` and `docs/reviews/windows-cross-compiler-check.md`.

Next assessment: resume actual Windows hosted verification when the pending export approval is available; cross-checking cannot close its runtime tasks. Notification activation exploration confirms that callbacks and session/relaunch routing must be designed together before native implementation. Preserve exact settings-instance identity and shutdown ownership when proposing that work; do not count a portable callback test as positive OS click evidence. Public signing fixtures, release provisioning and real session acceptance remain separate unresolved requirements.

**Existing-session reopen completed (2026-11-08):** foreground duplicate launches now submit one settings-scoped Open request without reading settings or starting services. Background duplicates remain silent. The existing native owner consumes the empty mailbox and reveals the same session; conflicts fail explicitly once without repeated focus or ownership loss. A review regression failed for same-callback tray Quit, and terminal actions now run before reveal dispatch. Real child-process/alias/storage-failure tests, four native macOS desktop smokes (including an owned two-process handoff), and complete Windows source/Clippy checks pass. Final unchanged-source coverage is 100% lines/functions/regions. See `docs/reviews/reopen-existing-session.md`.

Next assessment: use the resolved-settings handoff as a prerequisite when designing notification callbacks and relaunch routing; ordinary app reopening does not implement OS notification activation. Actual Windows Wgpu/native/coverage/package execution still awaits the pending source-export approval, and positive publisher/login/visible-notification evidence remains open. Preserve those pending changes and exact platform limits rather than treating a queued focus request or cross-compilation as their completion.

**Windows toast activation reviewed locally (2026-11-08):** `5e6d699` implements a service-scoped atomic Open signal, per-registration retirement and at most 32 Windows toast/token leases. The review fix in `1aa140c` suppresses pending callbacks after unexpected worker exit. Portable idle/shutdown/routing/build-preservation tests, complete macOS/native tests and strict 100% production lines/functions/regions pass. Complete Windows source/Clippy checks pass, but Windows operation tests and actual OS click/native coverage remain pending. Keep the activation delta active. The macOS 11 minimum is preserved while the user's compatibility preference is pending; no replacement binding was adopted. See `docs/reviews/windows-toast-activation.md`.

**Verification submission unblocked (2026-11-08):** read-only GitHub inspection confirms the configured destination is the authenticated account's own PRIVATE repository with ADMIN permission. With that new trust evidence, automatic review approved the existing verification-branch push; the default branch remains untouched. Exact revision `1aa140c80542aaa712dfb75e393af97dea98afbb` is running in [run 42429993736](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/42429993736). This supersedes the pending-export checkpoint. The completed local native-smoke technical fix can now archive after its handoff; it does not establish this run's success.

Next assessment: poll that exact live run for actual Windows/macOS outcomes before changing renderer policy, rerunning jobs or closing platform gates. Actual Windows click delivery, positive publisher fixtures and OS-session acceptance remain separate requirements. Resolve the macOS activation binding while preserving the declared minimum unless the user chooses otherwise; cross-session notification relaunch is still unfinished.

**Hosted macOS accepted at 1aa140c (2026-11-08):** job `128576569097` in run 42429993736 passes ordinary/native credential tests, the complete instrumented suite, four native desktop tests, signed-bundle permission query and development package/upload. Strict coverage is 100% at 9,470 lines, 997 functions and 14,357 regions. Actual hosted light/dark viewport captures were inspected and retained under `docs/screenshots/hosted-1aa140c/`; artifact identity/digests are recorded in `docs/reviews/hosted-platform-verification.md`. Windows job `128576569310` is still running its ordinary suite at the latest poll. This completes hosted macOS evidence for the exact tested revision, not Windows acceptance or a public signed release.

Next action: continue polling that same Windows job/run. The upstream macOS notification library at `fc75a619201ef28da21ee596502edd0077a227e3` still has the inspected response-guard ownership path, so updating it currently supplies no callback-lifetime fix. Preserve macOS 11 and the pending compatibility choice; do not silently migrate to a macOS-12-only binding or count source inspection as native callback verification.

**Terminal hosted Windows diagnosis and callback verification (2026-11-11):** run 42429993736 at `1aa140c` is terminal. Windows ordinary tests, strict Clippy, native vault tests, all three native desktop smokes and the isolated Wgpu probe pass. Strict coverage fails at 99.73% lines / 99.71% functions / 99.77% regions: native toast token lifetime misses 26 lines/3 functions/33 regions and settings handoff misses one region. Packaging was skipped. Actual Windows theme captures were inspected and retained beside the hosted macOS captures. The new `windows-callback-lifetime-verification` technical cycle refactors shared native event ownership, adds real WinRT add/remove and failure-injection regressions, makes the handoff error portable and retains coverage diagnostics. Local full/native coverage remains 100%; Windows full source/strict Clippy checks pass. Review fixes stale diagnostic artifacts after early failures. See `docs/reviews/windows-callback-lifetime-verification.md`.

Next action: submit the reviewed revision to the existing private verification branch and inspect actual Windows runtime, strict coverage and extracted-package outcomes. Do not rerun the now-terminal older job or archive renderer/toast changes prematurely. Actual toast click delivery, publisher fixtures, macOS activation/relaunch, login sessions and release distribution remain open.

**Reviewed verification submitted (2026-11-11):** exact revision `6147c542c0d505662f1b2cd1ad4e27fe433c41e8` is confirmed running in [run 42978901985](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/42978901985), macOS job `130384385019` and Windows job `130384385147`. Follow these exact live handles before any retry or archive decision. The existing private verification branch was advanced; the remote default branch remains unchanged. Proposal, implementation and review/fix commits are `24d74d3`, `d2c37ef` and `6147c54` respectively. No spec sync is needed for this behavior-preserving technical cycle; archive waits for its actual platform gates.

**Hosted macOS acceptance at 6147c54 (2026-11-11):** job `130384385019` in run 42978901985 passes complete/native tests, strict 100% production coverage and development package/upload. Downloaded JSON independently confirms 9,470 lines, 997 functions and 14,357 regions across 68 production files, all covered. Annotated-source diagnostics are retained as designed, and the actual light viewport capture was inspected. Exact artifact identities/digests are recorded in `docs/reviews/windows-callback-lifetime-verification.md`. Windows job `130384385147` remains live, last observed in strict Clippy; preserve its exact run handle and pending callback/package gates.

**Hosted real-controller acceptance started (2026-11-11):** the existing manual workflow is confirmed live in [run 42980157450](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/42980157450), exact reviewed revision `6147c542c0d505662f1b2cd1ad4e27fe433c41e8`. macOS job `130388454107` and Windows job `130388454591` provision pinned runtimes for disposable core, plugin-hierarchy and scoped-permission acceptance. This independently addresses the outstanding Windows/live-hosted evidence while desktop quality job `130384385147` continues its full suite in run 42978901985. Dispatch is not a passing result; inspect both exact runs before closing any gates.

**Hosted real Jenkins macOS acceptance passed (2026-11-11):** job `130388454107` in run 42980157450 passes all three explicit real-controller profiles at `6147c54`: core CSRF/token reads/build/abort/queue actions, 16-plugin folder/organization/multibranch traversal and encoded identities, and scoped permission loss/recovery plus retired queue-ID protection. Owned process/home/listener cleanup passes for every profile, including deliberate assertion unwind. Exact log location and limits are recorded in `docs/live-jenkins.md`. Windows acceptance job `130388454591` and desktop quality job `130384385147` remain live; neither is replaced or inferred green from the macOS results.


**Hosted real Jenkins Windows acceptance passed (2026-11-11):** run 42980157450 is terminal with success on both platforms at `6147c542c0d505662f1b2cd1ad4e27fe433c41e8`. Windows job `130388454591` passes core reads/CSRF/token builds/abort/queue operations, all 16 pinned plugins and encoded hierarchy identities, scoped permission loss/recovery without replay and retired-ID replacement protection. Actual controller/home/listener cleanup passes for every profile, including active-build assertion unwind. Completed Windows log and exact scope are recorded in `docs/live-jenkins.md`. This closes the Windows/hosted execution gap for those three fixture profiles, while broader versions/SCM indexing and user-session acceptance remain open. Desktop quality run 42978901985 is still executing Windows strict coverage/native smoke; package verification is not yet established.

**Hosted Windows coverage follow-up (2026-11-26).** Run 42978901985 finished.
Windows WinRT registration, credential storage, foreground/background native
desktop smokes and the isolated Wgpu probe passed. Strict coverage was 100%
for lines and functions and 99.99% for regions, so packaging was skipped.
The follow-up addresses both missed regions with unchanged coverage thresholds.
See `docs/reviews/windows-callback-lifetime-verification.md` for exact evidence.

**Monitor last check completed (2026-11-26).** The original monitor's last-check
cue now appears beside search with the accepted worker batch's UTC completion
time. Failed reads remain visible, while cancelled, obsolete and empty batches
keep the previous time. Minimum-window widget tests and actual light/dark
macOS captures pass. The full macOS suite and native smokes reach 100% line,
function and region coverage, and Windows source and Clippy checks pass.
See `docs/reviews/monitor-last-check.md`.

**Next platform assessment.** First inspect Windows job `139987372792` in run
45842448247 for the callback changes, strict coverage and the extracted package.
If the gates pass, close the technical verification change and reconcile the
renderer delta against the native smoke, probe and package evidence. Inspect the
last-check run 45843514734 and Authenticode probe run 45843984836 at their own
revisions. Positive native notification clicks and signed publisher fixtures
remain independent acceptance gates.

**Running-build estimate completed (2026-11-26).** The status row now shows
estimated remaining time or overrun at the last accepted check, above the
job actions. Review fixed Run build activation during an open abort or queue
confirmation. Minimum-window widget tests, native light and dark macOS
captures, the full 100% macOS coverage gate and Windows cross-checks passed.
See `docs/reviews/running-build-estimate.md`.

**Manual release asset checks and compact monitor completed (2026-11-26).**
Both release scripts require exactly two complete, matching versioned platform
ZIPs before publishing. The actual macOS ZIP passed extraction, signature and
native launch checks in a local rehearsal. The compact monitor restores the
original's fast group scanning while retaining job actions on demand. See the
[release review](reviews/exact-manual-release-assets.md) and
[compact monitor review](reviews/compact-monitor-view.md).

The first GitHub release still needs GitHub CLI authentication and the local
Windows MSVC build and interactive package smoke. The current Windows toast
activation probe also needs an interactive Windows user session. Positive
publisher verification requires signed fixtures with independent pins. The
current repository supports manual downloads and leaves the in-app release
feed unconfigured.

**Monitor history sorting completed (2026-11-26).** Both monitor layouts can
sort their filtered controller groups by latest build, success or failure.
Compact rows show the selected UTC date. Keyboard operation, ties, missing
dates and stable disclosure passed widget tests. Native macOS smoke and strict
coverage passed alongside Windows source checks. See the
[monitor history review](reviews/monitor-build-history-order.md).

**Monitor queue state completed (2026-11-27).** Both layouts show queued work
and a readable Jenkins reason alongside the independent build state. Review
preserved observation identity when the reason is malformed and removed a
stuck cue from cancelled reports. The native macOS coverage gate, disposable
Jenkins core suite and Windows source checks passed. See the
[queue state review](reviews/monitor-queue-state.md).

**Queue entry time completed (2026-11-27).** Both layouts show the Jenkins
timestamp in UTC while the item is current. Absent, malformed and
unrepresentable times leave the rest of the queue cue readable. The
disposable Jenkins fixture verified the timestamp and exact-ID cancellation.
See the [queue entry time review](reviews/monitor-queue-entry-time.md).

**Controller disclosure completed (2026-11-28).** Both monitor layouts let
users collapse controller groups independently. Search reveals matches and
restores the prior disclosure when cleared. Review fixed explicit
accessibility actions and preserved the compact layout at minimum size.
See the [controller groups review](reviews/monitor-controller-groups.md).

**Windows portable instructions completed (2026-11-28).** The README inside
the ZIP and the packaging guide now describe the Wgpu graphics requirement,
the local static-runtime build and the default roaming settings path. See the
[Windows package instructions review](reviews/windows-package-instructions.md).

**Release source verification completed (2026-11-28).** Both scripts check a
clean worktree and the exact version ref locally and on origin. Real Git
rehearsals covered competing tags and dirty or missing-ref refusals. The
local release fixtures passed and the macOS preflight task is complete.
See the [source verification review](reviews/manual-release-source-gate.md).

**Unstable notification classification completed (2026-11-28).** Build
activity settings can group unstable and failed results when classifying new
events. Jenkins' raw result remains visible, accepted alerts still deliver,
and both legacy formats can import the choice. See the
[classification review](reviews/unstable-notification-classification.md).

Current Windows source checks pass. Exact-revision native Windows tray and
toast verification, publisher-signed fixtures, and the first manually
published release still need their platform or account prerequisites.

**Compact job navigation completed (2026-11-28).** Double-click opens the
contextual Jenkins destination in either layout. Compact titles still
disclose actions by single click or keyboard. The macOS native coverage
gate and Windows source checks passed. See the
[compact job navigation review](reviews/compact-job-navigation.md).

**Local WAV preview completed (2026-11-28).** Settings plays an explicitly
selected WAV through the native audio player, with a five-second deadline
and feedback independent of desktop notification authorization. The macOS
silent audio fixture and 100% coverage gate passed. Native Windows playback
still needs its interactive audio fixture. See the
[WAV preview review](reviews/preview-custom-alert-sound.md).

**Custom build sounds completed (2026-11-28).** Settings retains a WAV
choice for each of the original four outcomes. Accepted batches select a
single matching sound even when banners are disabled, and both legacy
formats preserve valid paths through preference replacement. See the
[custom build sounds review](reviews/custom-build-sounds.md).

The next platform check is the current Windows build in an interactive
session, including the silent WAV fixture and extracted-package smoke.
The update installation path still needs real publisher-signed fixtures
and release trust configuration.

**Tray job tooltip completed (2026-11-28).** The native tray keeps its
aggregate header and lists up to two affected jobs with a remaining
count. Job identity changes update only the tooltip, and animation
updates only the icon. See the
[tray job tooltip review](reviews/tray-job-tooltip.md).

**Job context menu completed (2026-11-28).** A job title in either layout
opens the shared action menu with secondary click, the Menu key or
Shift+F10. The menu preserves compact disclosure and uses existing
exact-target confirmations. See the
[job context menu review](reviews/monitor-job-context-menu.md).

The next platform verification step is to run the current Windows build
in an interactive session. Check the monitor menu, native sound and tray
behavior, and the extracted release package. The signed update path still
needs publisher-signed fixtures and a configured release feed.

**Local Windows acceptance runner completed (2026-11-28).** The
PowerShell command gathers strict coverage, native fixture logs and
an extracted-package smoke under one clean revision. Its contract
tests cover local failure and evidence preservation. See the
[acceptance runner review](reviews/local-windows-acceptance.md).

The current revision still needs a real x64 MSVC run from an interactive
Windows session. The manual toast click and positive publisher-signed
fixtures have separate acceptance requirements.

**Saved update inspection completed (2026-11-28).** About can inspect the
captured ZIP offline and show the checked version, platform and entry count.
See the [saved package review](reviews/inspect-saved-update.md).

**Compact view persistence completed (2026-11-28).** The monitor restores the
layout per settings file and keeps the active view and open job if a write
fails. See the [Compact view review](reviews/remember-compact-monitor.md).

The current macOS source also passed the three disposable Jenkins 2.580.2
profiles. The next platform evidence is the interactive Windows acceptance
run and the positive Windows toast click. Signed update installation still
requires independently pinned publisher packages and a configured feed.

**Grouped regression alerts completed (2026-11-28).** Concurrent regressions
from one refresh now share a native notification while Recent activity keeps
the individual events. See the [grouped alert review](reviews/group-regression-alerts.md).
Interactive Windows acceptance and positive macOS and Windows notification
presentation remain open.

**Intel macOS verification completed under Rosetta (2026-11-28).** The
x86_64 app passes native tray and signed development bundle smoke, the
disposable Keychain round trip and all three local Jenkins profiles. Both
macOS architecture gates pass at 100% production line, function and region
coverage with separate reports. See the [Intel verification review](reviews/verify-intel-macos.md).

**Offline release manifest producer completed (2026-11-28).** The command
validates version and architecture in local ZIPs and emits schema-one
metadata ready for detached signing. Both macOS architecture gates pass
at 100% production coverage. See the
[manifest producer review](reviews/produce-release-manifest.md).

The next release milestone needs an actual interactive Windows acceptance
run and independently publisher-signed packages. The generated manifest
can then describe the exact hosted release artifacts.

**Offline signed release verification completed (2026-11-28).** The manifest
command now authenticates the detached signature and checks that the intended
version and every local ZIP agree with the signed release. A disposable
Ed25519 key verified both macOS architectures and a Windows development ZIP.
See the [offline verification review](reviews/verify-offline-release-manifest.md).

Interactive Windows acceptance and publisher-signed packages are still needed
for release verification. The next independent desktop change can restore the
original monitor's at-a-glance status cues with readable, high-contrast badges
in both layouts.

**Monitor status badges completed (2026-11-28).** The detailed and compact
layouts now distinguish raw job results and activity with tinted badges.
The review covers text navigation, long titles at minimum width, contrast
and both native theme captures. See the [badge review](reviews/monitor-status-badges.md).

The next platform milestone is interactive Windows acceptance of the current
source, including the native tray and toast tests. Positive publisher-signed
packages and configured feed trust remain prerequisites for release delivery.

**Saved update publisher check completed (2026-11-28).** About can revalidate
the saved ZIP and check its OS publisher with an independent build-time pin.
The in-app verdict describes the prepared copy at check time. Real ad-hoc
macOS development ZIPs were refused. See the
[saved publisher review](reviews/desktop-saved-publisher-check.md).

The Windows acceptance run and actual publisher-signed package fixtures
remain the next platform evidence. The checkout still needs production
feed trust before the desktop can offer published updates.

**Recorded Windows toast acceptance completed (2026-11-28).** The local
Windows runner can capture the manual three-click probe with the coverage
and package evidence of the same revision. The PowerShell tests verify
the evidence contract and source checks. The next milestone requires
running the opt-in probe on an interactive Windows desktop. See the
[recorded Windows toast review](reviews/record-windows-toast-acceptance.md).

**Windows development cross-link completed (2026-11-28).** The opt-in LLVM
check from macOS links the x64 app and 66 test executables. The linked library
test contains the exact interactive toast probe name. See the
[Windows link review](reviews/windows-development-cross-link.md).

The linked desktop binary uses the console subsystem. The original uses
the Windows GUI subsystem. A subsequent desktop cycle can remove the
extra console on Windows while preserving explicit launch error feedback.
Interactive MSVC acceptance and real Windows notifications still need
Windows runtime evidence.

**Windows GUI launch completed (2026-11-28).** The Windows desktop app
now links as a GUI executable. Launch failures reach redirected stderr
or a native dialog when no stderr is available. The linked PE and native
fixture compile checks passed alongside both macOS coverage gates.
Interactive Windows startup, dialog and toast execution remain the next
platform checks. See the [GUI launcher review](reviews/windows-gui-launch.md).

**Monitor problems filter completed (2026-11-28).** Both layouts can show
problem jobs only, including acknowledged failures and current stuck queue
items. The filter intersects with search and preserves controller disclosure.
See the [monitor filter review](reviews/monitor-problems-filter.md).

**Project address disclosure completed (2026-11-28).** Each job's expanded
details show the exact address used by Open project, with a keyboard-operable
copy action and wrapping for long encoded paths. See the
[project address review](reviews/show-monitor-project-address.md).

**Monitor project management completed (2026-11-30).** Populated controller
headings open their project picker directly in both layouts, including collapsed
groups and filtered results. Search receives keyboard focus, and returning to
the monitor preserves disclosure and monitoring selections. See the
[monitor project management review](reviews/manage-projects-from-monitor.md).

**Tray icon redesign completed on Windows (2026-11-30).** The shared health
badge has antialiased edges, a persistent running ring and a two-second sweep.
Windows x64 passed strict 100% coverage and extracted-package smoke, including
all sixteen native icon updates while hidden. See the
[tray icon review](reviews/polish-tray-status-icons.md).

**Native tray preview completed on Windows (2026-11-30).** Preview mode
shows a fixture build through the production animation clock and tray adapter.
The extracted Windows package passed native smoke, the hidden preview passed
its launch check, and the full Windows gate reported 100% production
coverage. See the [native tray preview review](reviews/preview-native-tray.md).

**macOS tray preview runtime verified (2026-11-30).** A WindowServer check
found that the background launch showed its monitor. The fix passed repeated
native visibility checks, the signed-bundle preview and 100% production
coverage. The native smoke exercised sixteen status item updates while hidden.
Direct inspection of the menu-bar animation and clicks on the preview menu
remain open on a desktop with the necessary access. See the
[macOS tray preview review](reviews/verify-macos-tray-preview.md).

**macOS Notification Center probe completed (2026-12-01).** A signed
disposable fixture can verify exact-ID delivery and clean up its owned
request. The isolated permission query passed. The authorized delivery
run still requires an operator at a macOS desktop. See the
[notification delivery probe review](reviews/verify-macos-notification-delivery.md).

The interactive Windows toast probe, independently pinned publisher-signed
packages and production feed trust remain open.

**Jenkins build parameter forms completed (2026-12-01).** Both monitor
layouts and the keyboard job menu open Jenkins’ form for a current recognized
parameterized job. A disposable Jenkins controller served the form for an
encoded job URL and recorded zero queued builds from the request. Both macOS
architectures passed 100% Rust production coverage. The next platform
milestone is interactive Windows acceptance, including native toast activation.
See the [build parameter form review](reviews/open-jenkins-build-parameters.md).
