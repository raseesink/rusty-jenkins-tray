# Validation record

> **Hosted CI retired (2026-11-26).** The push/pull-request `Rust quality` workflow was removed to avoid GitHub Actions minutes. Hosted results below are historical evidence at their recorded revisions. The Windows extract/digest/smoke gate now runs in the local release procedure; see `docs/releasing.md`.

## About and session diagnostics

- TDD red: journal and desktop tests failed for missing APIs; Settings return exposed a retained removal confirmation. The closed-event journal, aggregate report and About navigation now pass their focused tests.
- Review reproduced build submission and Settings persistence during genuine same-frame About navigation, then fixed both paths. Tests inject both AccessKit requests into one raw input frame; ordinary queued harness clicks process separate frames. Already accepted builds continue and request refresh on completion. See `docs/reviews/about-session-diagnostics.md`.
- Final clean full gate: 328 passing test executions, including four explicit macOS native smoke executions. Production coverage is 8331/8331 regions, 602/602 functions and 5530/5530 lines (100% each), without project-source exclusions. Formatting, strict all-target/all-feature Clippy and strict OpenSpec validation pass. Branch coverage is not measured.
- Widget checks verify minimum-size layout, metadata, explicit exact CopyText requests, no implicit copying, revision filtering, failed-job totals, terminal failure deduplication, 64-event ordering and Hide/Quit/draft cleanup. The inspected native fixture capture is `docs/screenshots/about-session-diagnostics.png`; its temporary preview source was removed.
- OS clipboard delivery, Windows runtime and live Jenkins remain unverified. History is memory-only; persistent startup/crash logging and update delivery remain open. No real settings, credentials or external controllers were accessed by the preview.

## Login-launch controls

- TDD red: target/storage, worker and panel stages failed for missing public APIs before their final implementation. Tests now cover both platform formats, exact round-trip ownership, path/command bounds and malformed entries.
- Real disposable files verify read-only inspection, complete enable/disable, symlink/directory/encoding/size/read-only failures, shared-gate contention, stale/foreign protection and failed mutation/readback. Native macOS `plutil` accepts the generated argument array, label, Aqua restriction and RunAtLoad without KeepAlive.
- Worker/widget/session tests verify explicit inspection, enable/disable, captured replacement and dismissal, changed/foreign entries, storage/panic errors, single admission, accepted changes through hide/Quit, responsive shutdown and no Jenkins refresh. The actual native Settings panel was inspected in `docs/screenshots/login-launch-settings.png`; the preview used an in-memory store, and its temporary source was removed.
- Review reproduced and fixed Windows namespace aliases being accepted after extended-prefix conversion, and XML-forbidden FFFE/FFFF scalars being accepted in macOS paths. Both are rejected before registration; see `docs/reviews/login-launch-controls.md`.
- Final clean full gate after review: 320 passing test executions, including four explicit macOS native smoke executions, with 8159/8159 production regions, 590/590 functions and 5405/5405 lines (100% each), with no source exclusions. Formatting, strict all-target/all-feature Clippy and strict change validation pass. Branch coverage is not measured.
- Exact login/ownership module copies and disposable registry/native-context tests compile and pass strict Clippy for x86_64-pc-windows-gnu against real dependencies in an isolated checker. This is module/test compilation, not full-app or Windows runtime proof. Actual OS login execution remains unverified on both platforms. No test or preview wrote a real login/startup registration.

## Background startup and instance ownership

- TDD red: tests failed for the missing ownership module, launch option and duplicate outcome before implementation.
- Real file/child-process tests verify nonblocking contention, stable artifacts, unchanged settings, independent targets, relative/dot/symlink aliases, dangling targets, unsupported artifacts, read-only files, invalid/root/overlong paths and reacquisition after abruptly killing an owner. Actual executable duplicates exit before parsing deliberately invalid settings; background returns success and interactive returns a redacted tray-directed error.
- Verification exposed an immediate-reacquisition failure while process-spawning tests ran in parallel. Normal guard drop now explicitly unlocks before closing; five repeated instrumented process-test runs passed after the correction. OS cleanup still releases ownership on abrupt termination.
- Headless native/launcher tests verify admission before preparation, ownership across the injected event loop and release after errors, missing OS settings location, fixture isolation, both initial visibility modes, same-session Open and tray-failure reveal. Actual native background smoke passes alongside foreground/signed-bundle and notification smoke.
- Review reproduced and fixed ownership artifacts being admitted as another session's settings target, and duplicate background success bypassing a required bundle identity check. Reserved filenames now reject aliases/case variants; bundle requirements validate before ownership creation. See `docs/reviews/background-instance-lifecycle.md`.
- Final clean full gate after review passes 299 test executions, including four explicit macOS native smoke executions, with 7398/7398 production regions, 529/529 functions and 4900/4900 lines (100% each), without source exclusions. Formatting, strict all-target/all-feature Clippy and strict change validation pass. Branch coverage is not measured. The exact ownership module compiles for x86_64-pc-windows-gnu; this does not establish full-app or Windows runtime verification.
- No user login/startup registration was changed. Persistent registration controls remain the next cycle.

## Desktop queue cancellation

- TDD red: tests failed for missing queue target/worker/source and desktop confirmation APIs before production implementation.
- Pure and worker tests verify positive signed-64-bit eligibility, independent running/stuck/result state, healthy report requirements, captured controller/job/ID, shared busy/stopped/selection guards, panic redaction and completion after selection changes/Quit. Loopback source tests verify controller-only credentials, vault failure before network and no project-options reads, exact controller cancellation path and typed HTTP failures.
- Actual widget tests verify keyboard/mouse confirmation, changed/missing/error/cancelled/unsupported observations, monitor failure, mutual abort/queue prompt replacement, close/hide/Settings/deselection/Quit dismissal, long-identity scrolling, operation-specific pending/result/404 feedback, unchanged raw observations, success refresh and responsive shutdown. The real fixture-window capture is `docs/screenshots/queue-cancellation-confirmation.png`; its non-network preview used no user settings or vault and its temporary source was removed.
- Review reproduced and fixed a rejected abort clearing a valid queue confirmation. Both prompt handlers now explicitly prioritize dismissal, with same-frame regression coverage. See `docs/reviews/desktop-queue-cancellation.md`.
- Final clean full coverage gate after review fixes: 283 passing executions, including three explicit macOS native smoke executions; 7235/7235 production regions, 520/520 functions and 4796/4796 lines (100% each), without source exclusions. Formatting, strict all-target/all-feature Clippy and strict change validation pass. Branch coverage is not measured. Live Jenkins and Windows runtime remain unverified.

## Queue cancellation client

- TDD red: loopback tests failed to compile for the missing cancellation API and invalid-ID variant, before production changes.
- All 21 HTTP write tests pass, including exact controller queue POST, positive signed-64-bit boundaries, pre-network ID rejection, token authentication, anonymous crumb/session reuse, disabled crumb issuer, preparation failures, strict 204 acknowledgement, explicit 404/other failures, refused redirects, dropped response and actual timeout without replay.
- Formatting, strict all-target/all-feature Clippy and strict OpenSpec change validation pass. The clean full coverage gate, including explicit native macOS desktop/notification smoke tests, passes. Production coverage: 6957/6957 regions, 504/504 functions and 4623/4623 lines (100% each), without source exclusions. Branch coverage is not measured.
- This cycle supplies the controller-level client boundary. Desktop confirmation and shared action-worker integration follow separately. No live Jenkins controller or actual Windows runtime was exercised.
- Review strengthened case-sensitive endpoint assertions and added root/nested/encoded controller contexts with an exact ID beyond floating-point precision. All 22 HTTP write tests pass; production source was unchanged after the clean gate's 269 passing executions. See `docs/reviews/queue-cancellation-client.md`.

## Observed numbered build abort

- TDD red: new tests failed for missing AbortTarget/operation/worker/client and confirmation APIs. Review regressions reproduced duplicate Location acknowledgement and abort eligibility after monitoring failure; both pass after fixes.
- Final clean suite: 257 default tests plus three explicit macOS native smoke executions pass (260 total). Formatting, strict Clippy and strict change validation pass. Measured macOS production coverage: 6930/6930 regions, 503/503 functions and 4611/4611 lines (100% each), without project-source exclusions. Branch coverage is not measured.
- Real loopback HTTP verifies exact encoded numbered POST, authentication/crumb sessions, strict single-header redirect acknowledgement without following, one-shot uncertain failures and vault failure before networking. Worker/widget/session tests verify captured number, stale/unknown/failed-monitor rejection, shared admission, keyboard confirmation, dismissal, scrolling, old-number feedback, refresh and responsive shutdown. See `docs/reviews/observed-build-abort.md` and the retained native fixture-window screenshot.
- No external controller, real abort, user credentials or settings were used. Queue cancellation, live Jenkins and Windows runtime remain unverified.

## Per-project build tokens and cause text

- TDD red: new vault/HTTP tests failed for missing build-options APIs. Review regressions reproduced silent control trimming, trailing-slash identity collapse and unreachable Close controls for long job paths; all pass after fixes.
- Final clean coverage: 243 default tests plus three explicit macOS native smoke executions pass (246 total). Formatting, strict Clippy and strict change validation pass. Measured macOS production coverage: 6570/6570 regions, 481/481 functions and 4402/4402 lines (100% each), without project-source exclusions. Branch coverage is not measured.
- Three separately invoked disposable Keychain tests pass, including native build-options replacement/restart/delete with a maximum escaped payload. Exact identity, controller credential isolation, corrupt/unavailable entries, encoded form fields, preserved CSRF, one-shot submission, widgets, stale results, draft/undo cleanup, long-path scrolling and responsive lifecycle are covered. See `docs/reviews/project-build-options.md` and `docs/screenshots/project-build-options.png`.
- No real user settings, existing credentials or external Jenkins controller were used. Windows runtime and live Jenkins remain unverified.

## Windows portable development package

- TDD red: the first PE packaging test failed for the missing module/API. Focused builder/CLI tests pass after implementation. Review red: altered README entry casing was accepted by PowerShell's default comparison; the new contract regression passes after enforcing case-sensitive names.
- Final clean Rust suite: 227 default tests and three explicit macOS native smoke executions pass. Formatting, strict Clippy and strict OpenSpec change validation pass. Measured macOS production coverage: 5993/5993 regions, 439/439 functions and 4057/4057 lines (100% each), with no project-source exclusions. Branch coverage is not measured.
- PE bounds/entry checks, exact deterministic ZIP contents/hash/bytes, CLI behavior, private-data isolation, failure cleanup and publication races are covered. An actual fixture ZIP made by the CLI also passes independent Python ZIP/CRC/digest and system unzip checks. Both PowerShell files parse and all eleven verifier contract cases pass with a simulated process; workflow YAML parses. See `docs/reviews/windows-portable-package.md`.
- Windows release build and extracted native runtime are configured as gates before artifact upload, but have not run here. No Windows host or Git remote is connected; the GNU cross-check stops at missing MinGW GCC. These checks do not establish actual Windows support or positive native notifications.

## Configurable refresh interval

- TDD red: new tests failed to compile for missing interval accessors, validation error, Settings editor and configurable scheduling helper. Focused tests pass after implementation.
- Full default suite: 217 tests pass. Clean combined coverage: 220 test executions including real macOS window/tray and signed query-only notification smoke; 5698/5698 regions, 415/415 functions and 3899/3899 production lines (100% each), with no production-source exclusions. Strengthened review tests pass independently and under coverage. Branch coverage is not measured.
- Formatting, strict Clippy and strict change validation pass. Old-file compatibility, strict persisted types/ranges, widget keyboard input, retry/no-op saves, disk-before-refresh publication, retained session policy/activity, simultaneous preference edits, custom/default real worker waits and saturation are covered. See `docs/reviews/configurable-refresh-interval.md` and the actual fixture-window capture `docs/screenshots/refresh-interval.png`.
- Windows runtime and live Jenkins remain unverified.

## Monitor project removal

- Default suite: 212 tests pass. Clean combined suite: 215 executions pass, including real macOS window/tray and signed-bundle/query-only notification smoke.
- Formatting, strict Clippy and strict change validation pass. Production coverage: 5605/5605 regions, 408/408 functions and 3822/3822 lines (100% each), without production-source exclusions. Branch coverage is not measured.
- Exact encoded identities shared across controllers, missing discovery, preserved drafts/preferences, no-op writes, storage rollback/retry, keyboard activation, disk-before-publication, immediate tray pruning, stale reports, queued alert invalidation and accepted build completion are covered. See `docs/reviews/monitor-project-removal.md` and the retained native fixture-window screenshot.
- Windows runtime and live Jenkins remain unverified.

## Build status core

- TDD red: `cargo +stable test --offline` failed with E0432 for missing BuildResult, BuildStatus, and aggregate before implementing the library.
- Green: six integration tests passed, including the full seven-by-seven severity pair matrix and all activity flag combinations.
- Coverage on macOS arm64, Rust 1.99.1, cargo-llvm-cov 0.9.1: 48/48 regions, 3/3 functions, 21/21 lines (100% each), no source exclusions. Branch coverage is not measured.
- CI configured for macOS and Windows, not yet run remotely.
- Review added mixed-case coverage for every result and server-grouping invariance: seven tests pass after review; production coverage totals remain unchanged. See `docs/reviews/build-status-core.md`.

## Tray presentation

- TDD red: tray integration tests failed with E0432 (missing tray module) before implementation.
- Green: 11 total tests pass (seven domain, four presentation). Presentation tests cover all result/activity combinations, eight distinct frames, 125 ms boundaries, one-second wrap, maximum elapsed time, idle determinism, glyph distinction, colors, badges, corners, and exact tooltips.
- Coverage: 141/141 regions, 5/5 functions, 83/83 lines, all 100%, without source exclusions.
- Inspected an actual RGBA render contact sheet on light/dark backgrounds, generated by a temporary Rust consumer and converted from PPM to PNG. These are renderer pixels, not a native tray screenshot.
- Fixed new Rust 1.99 Clippy guidance to use typed pixel chunks in the tests. Native integration and Windows runtime checks remain outstanding.
- Review regression: activity overwrote a disk-edge pixel. A failing pixel-invariance test reproduced it; clipping the orbit outside the disk fixes it. Twelve tests pass after review, with 144/144 regions, 5/5 functions, and 85/85 lines covered. See `docs/reviews/tray-presentation.md`.

## Jenkins read client

- TDD red: integration tests failed with missing jenkins module and serde_json dependency before implementation.
- Green: 19 tests pass (seven domain, five tray, seven Jenkins), including real loopback HTTP requests, authentication, path/context encoding, typed/absent build history, every health/activity/queue combination, initialization failures, HTTP errors/redirects, malformed payloads, oversized/truncated responses, connection refusal and timeout.
- Formatting and Clippy with warnings denied pass. Local coverage: 308/308 regions, 14/14 functions, 182/182 lines (100% each), no project-source exclusions.
- Dependency lockfile now includes reqwest 0.13.5, Rustls, serde, and serde_json. HTTPS verification stays enabled; custom roots/proxies can be supplied with a builder. A live Jenkins instance, real TLS endpoint, and Windows runtime remain unverified.
- Review closes test gaps in exact authentication bytes, exact size-limit acceptance, post-header body timeout, custom redirect-policy refusal, and password-only URL userinfo. 22 tests pass; coverage remains 308/308 regions, 14/14 functions, 182/182 lines. See `docs/reviews/jenkins-read-client.md`.

## Recursive job discovery

- TDD red: discovery tests failed with missing DiscoveryError and discover before implementation.
- Green: 29 tests pass (seven new discovery tests). Real HTTP sequences verify container classes/missing-color fallback, depth-first paths including branch slashes, duplicate/cyclic URLs, zero/exact/exceeded budgets, empty results, unsafe container/leaf URLs, root/subtree errors and a 96-level hierarchy.
- Fixed fixture portability: accepted sockets inherited nonblocking mode on macOS; explicitly restored blocking mode before applying the read deadline.
- Formatting, Clippy with warnings denied, and strict OpenSpec validation pass. Local coverage: 393/393 regions, 18/18 functions, 230/230 lines (100% each), no project-source exclusions.
- Live Jenkins, native desktop/tray integration and Windows runtime verification remain outstanding.
- Review adds exact recursive authentication assertions and proof that the resource budget prevents an additional container request. 31 tests pass; coverage remains 393/393 regions, 18/18 functions, 230/230 lines. See `docs/reviews/recursive-job-discovery.md`.

## Persistent project selection

- TDD red: configuration tests failed for missing config module and tempfile dependency before implementation.
- Green: 42 tests pass, including 11 settings tests. Real filesystem tests cover directory creation, initial save, overwrite/restart, relative filenames, empty documents, corrupt/unsupported/secret-bearing documents, actual storage failures, mutation rollback, independent selections, endpoint relocation, and complete-document reads during 20 replacements.
- Formatting, Clippy with warnings denied and strict OpenSpec validation pass. Local coverage: 666/666 regions, 37/37 functions, 401/401 lines (100% each), no project-source exclusions.
- atomicwrites 0.4.4 provides platform replacement and syncing; tempfile 3.27.0 supplies isolated test paths. Native credential storage, live Jenkins, native desktop/tray and Windows runtime verification remain outstanding.
- Review regression: opening an empty path was accepted as a missing file; a failing test reproduced this before filename validation was added. 43 tests now pass; coverage is 670/670 regions, 37/37 functions, 404/404 lines. See `docs/reviews/persistent-project-selection.md`.

## Native controller credentials

- TDD red: credential tests failed for missing credentials module and keyring-core dependency before implementation.
- Green: 51 tests pass in the default suite; one native smoke is separately invoked. Injected keyring-store tests cover identity, replacement/delete, corruption/unknown versions/invalid payload fields, entry/backend errors, invalid inputs, redacted diagnostics and exact authenticated/anonymous HTTP behavior.
- Actual macOS Keychain smoke passed: a generated disposable controller entry survived a fresh native provider, was replaced, and was deleted. Windows native smoke is configured in CI, not yet executed.
- Formatting, Clippy with warnings denied and strict OpenSpec validation pass. Coverage: 823/823 regions, 55/55 functions, 498/498 lines (100% each), without project-source exclusions.
- Explicit dependencies: keyring-core 1.0.1, apple-native-keyring-store 1.0.2, windows-native-keyring-store 1.1.0 and zeroize 1.9.1. Owned Jenkins client credentials now zeroize, including initialization-failure paths. Native UI/tray, live-controller and Windows runtime verification remain outstanding.
- Review regression reproduced raw-URL account collisions on a case-insensitive store. Fixed identity with lowercase SHA-256 (sha2 0.11.1), and added a stable account-format vector, long-URL bound and extended native smoke. 53 default tests plus the explicitly invoked macOS Keychain smoke pass. Coverage is now 839/839 regions, 55/55 functions, 504/504 lines. See `docs/reviews/native-controller-credentials.md`.

## Selected job polling

- TDD red: `cargo test --test selected_job_polling --offline` failed for the missing polling module and WorkerUpdate before implementation.
- Green: 65 default tests pass, with 12 new polling tests. Deterministic clocks verify stale snapshots, recovery, selection reconciliation, cancelled-batch rollback and completion-relative scheduling. Gated threads verify coalescing, request IDs, cancellation, stop/join, receiver closure and panic handling. An actual worker timer starts the second batch at least 15 seconds after the first completion.
- Real loopback HTTP verifies per-batch client reuse, credential rotation, setup-failure caching and saved-selection → vault → HTTP → worker → tray integration despite independent job failures.
- Formatting, Clippy with warnings denied and strict OpenSpec validation pass. Local coverage: 1104/1104 regions, 77/77 functions, 695/695 lines (100% each), without project-source exclusions. Native worker code is included; branch coverage is not measured.
- Blocking operations are cooperatively cancelled after returning; secure-store authorization cannot be forcibly interrupted. Native UI/tray, live Jenkins and Windows runtime verification remain outstanding.
- Review adds distinct-controller authentication/result isolation and label/endpoint relocation checks. 67 default tests pass; coverage totals remain unchanged. See `docs/reviews/selected-job-polling.md`.

## Build notification policy

- TDD red: `cargo test --test build_notifications --offline` failed with E0432 for the missing notifications module before implementation.
- Green: 75 default tests pass, including eight new policy tests. A complete four-by-four terminal transition matrix checks exact event kinds and owned identity. Multi-step histories verify starts/completions, silent startup, duplicate/lower-number suppression, missing/unknown details, stale/cancelled reports, fallback building metadata and muted-history advancement.
- Acknowledgement tests verify build expiration, project persistence/clearing, independent activity, stale visibility/recovery, selection/controller isolation and real Poller report integration without raw snapshot mutation.
- Formatting, Clippy with warnings denied and strict OpenSpec validation pass. Coverage: 1357/1357 regions, 98/98 functions, 865/865 lines (100% each), no project-source exclusions. Branch coverage is not measured.
- This validates portable policy. Native notifications/sounds and desktop controls, live Jenkins and Windows runtime verification remain outstanding.
- Review adds concurrent-build metadata/color distinction and acknowledgement recovery/result-change checks. 77 default tests pass; coverage totals remain unchanged. See `docs/reviews/build-notification-policy.md`.

## Desktop and native tray shell

- TDD red: desktop integration/UI tests failed for the missing desktop module, eframe and egui_kittest before implementation.
- Green: 93 default tests pass, including six native-adapter unit tests and nine desktop/widget tests; the executable native smoke is separately invoked. Actual widgets verify search, themes, refresh/cancel, acknowledgements and lifecycle actions. Injected boundaries exercise worker/tray/framework errors, redacted diagnostics, revision filtering and cooperative shutdown.
- Real macOS window/tray smoke passed: accepted fixture report, all eight animation frames, hide/reopen, both app-only light/dark captures and clean shutdown. Captures are inspected and retained in `docs/screenshots/`. This proves native creation/setters and app lifecycle; status-bar pixels and every OS interaction are not asserted.
- Combined clean coverage includes all shipping Rust source, executable and native adapter: 100% lines/functions/regions, without project-source exclusions. Exact post-review totals are recorded in the review report. Branch coverage is not measured. Formatting, Clippy with warnings denied and strict OpenSpec validation pass.
- Windows builds/native smoke are configured in CI but have not run. Live Jenkins, settings editing, OS settings paths, native notifications/sounds, actions and delivery remain incomplete. See `docs/desktop.md` for runtime and smoke instructions.

## Desktop controller settings

- TDD red: editor/widget tests failed for the missing desktop::settings module; session tests failed for missing editor/reconciliation APIs before implementation.
- Green: 103 default tests plus the explicitly invoked macOS native window/tray smoke pass. Five settings tests cover actual widget add/edit/cancel/removal/error actions, real filesystem replacement failure and restart, validation, relative selection preservation and pure default/override resolution. Added session tests verify first save before any report, preserved acknowledgements, immediate removal, superseded-report rejection and durable save despite worker failure. A native-adapter test verifies default-location save/restart using an injected temporary OS directory.
- Clean combined production coverage: 2565/2565 regions, 189/189 functions and 1628/1628 lines (100% each), including executable/native adapter and settings UI, with no project-source exclusions. Branch coverage is not measured. Formatting, strict Clippy and strict OpenSpec validation pass.
- Rendered the actual Desktop settings page in a temporary macOS fixture-window harness, captured only its viewport and inspected the retained `docs/screenshots/controller-settings.png`. The temporary harness was removed; this image is layout evidence rather than automated native input coverage.
- Direct dependency dirs 6.0.0 delegates standard configuration directory lookup to OS mechanisms. No actual user configuration or credentials were read/written by the tests or preview. Windows native execution, project discovery/selection UI, credential editing/cleanup and remaining application parity are still pending.

## Desktop project selection

- TDD red: cancellation/worker tests failed for missing discovery APIs; picker tests failed for missing selection methods; the shutdown regression demonstrated the desktop closing before discovery finished.
- Green: 116 default tests and the explicitly invoked macOS native shell smoke pass. Real local HTTP verifies authenticated/anonymous discovery and cancellation before/between/after reads. Gated threads prove serialized/coalesced requests, obsolete publication suppression, nonblocking stop, panic and closed-consumer handling. Controlled result channels prove current revision/controller filtering and explicit producer closure.
- Real widgets exercise search, individual/visible selection, clear-all, saved missing choices and storage-error rollback. Session tests verify disk-before-monitoring publication, immediate tray pruning, hidden-page discovery progress and responsive two-worker shutdown, including panic cleanup.
- Clean combined shipping-source coverage: 3084/3084 regions, 229/229 functions and 2109/2109 lines (100% each), without source exclusions. Branch coverage is not measured. Formatting, strict Clippy and strict OpenSpec validation pass.
- Rendered the actual Settings/project-picker page with a temporary macOS fixture-window harness, inspected its own viewport capture and retained `docs/screenshots/project-picker.png`; the temporary harness was removed. No user settings, credentials or external controllers were accessed by tests or preview. Windows runtime, live Jenkins and remaining application parity are still unverified.

## Desktop authentication

- TDD red: credential worker tests failed for the missing authentication module; model/widget tests failed for missing protected credential controls; the session integration test failed for the missing settings authentication field.
- Green: 131 default tests and the explicitly invoked macOS desktop smoke pass. Worker tests verify real injected-vault presence/save/replacement/forget, ordered mutation draining after stop/consumer closure, typed panic/errors and obsolete presence suppression. Model/widgets verify masked token entry, validation and backend failures, current-controller results, cleared drafts, confirmed forget, stopped/unavailable workers and cleared seeded text-edit undo history.
- Session tests verify hidden-page completion, fresh monitoring revision, unchanged settings bytes, identity-edit guards, draft cleanup and responsive Quit during a gated credential write. A saved-address test verifies Forget does not target an unsaved URL draft.
- Both disposable native Keychain smoke tests pass, including credential-worker save/presence/forget and fresh-provider readback. No existing user entry is searched or modified. The native desktop smoke stays independent of user settings/credentials.
- Combined shipping-source coverage: 3641/3641 regions, 261/261 functions and 2451/2451 lines (100% each), without source exclusions. Branch coverage is not measured. Formatting, strict Clippy and strict OpenSpec validation pass.
- Inspected the actual masked form in a temporary macOS fixture window and retained `docs/screenshots/authentication.png`; the temporary harness was removed. Windows execution, live Jenkins and remaining application parity remain unverified.

## Notification preferences and session activity

- TDD red: new configuration/widget/session tests failed for missing preference accessors, serialized event identities, UI controls and desktop activity storage.
- Green: 139 default tests and the explicitly invoked macOS native desktop smoke pass. Real files verify read-only version-one opening, successful version-two upgrade, exact event IDs, preference restart, malformed/unknown preference rejection and failed-write rollback. Actual widgets verify master/per-kind persistence and preserved disabled choices.
- Session tests verify committed preference application without an extra network refresh, disabled-history advancement without replay, bounded/ordered retention, clear-without-replay, acknowledgement/obsolete/stale/cancelled silence and continued recording after a failed preference save.
- Clean combined shipping-source coverage: 3804/3804 regions, 270/270 functions and 2560/2560 lines (100% each), with no source exclusions. Branch coverage is not measured. Formatting, strict Clippy and strict OpenSpec validation pass.
- Inspected the actual preference and activity views in a temporary macOS fixture-window harness. Captures are retained as `docs/screenshots/notification-preferences.png` and `docs/screenshots/activity.png`; the temporary harness was removed. No external controller, user settings or native credential data was accessed. Native alert/sound delivery, Windows runtime and remaining application parity remain unverified.

## macOS development bundle

- TDD red: packaging tests failed for the missing bundle module/CLI; required-identity launch tests failed before the flags existed. An added malformed-input regression also showed that codesign accepts magic-number-only data; structural executable validation now rejects it before signing.
- 154 default tests cover metadata/layout/version rules, executable validation, CLI exit behavior, input permissions, preserved source, existing/racing destinations and cleanup at every injected filesystem/signing failure. Launch tests verify explicit output paths, identity rejection and fixture isolation.
- Both actual macOS native smoke tests pass. The new bundle smoke verifies published metadata/signature, ZIP extraction and extracted signature, then runs the extracted app from an unrelated working directory with the expected Foundation identity and external captures. Native tray animation, hide/reopen and clean shutdown complete without changing bundle bytes or reading user settings/credentials.
- Clean shipping-source coverage: 4250/4250 regions, 306/306 functions and 2876/2876 lines (100% each), including both executables and native helpers; no source exclusions. Formatting, strict Clippy and strict OpenSpec validation pass. Branch coverage is not measured.
- macOS CI now packages an ad-hoc development app and uploads a permission-preserving ZIP. No remote CI or Windows runtime was executed locally. The declared macOS 11.0 baseline follows binary build metadata, rather than older-OS execution. Native alert/sound integration, release signing/notarization, Windows installation and remaining parity are outstanding.

- Review reproduced and fixed a parser panic on overflowing entry-point arithmetic. Bounded command parsing and checked segment ranges now reject malformed images without full symbol/VM parsing. See `docs/reviews/macos-app-bundle.md`.

## Project and console browser actions

- TDD red: destination tests failed for the missing navigation module; widget tests failed for missing browser actions. Review regressions reproduced encoded-slash traversal acceptance before the fix.
- Destination tests cover controller contexts, encoded branches, unsafe references, missing/stale builds, untrusted payload URLs and status-based defaults. Widget tests capture real OpenUrl output for buttons and double-click, including no navigation on single-click/invalid destinations, missing-build disablement and acknowledgement independence.
- Formatting, strict all-target/all-feature Clippy, full tests and clean shipping-source coverage pass: 4375/4375 regions, 312/312 functions and 2942/2942 lines (100% each), with no exclusions. Both real macOS native window/tray smoke tests pass. Branch coverage is not measured.
- eframe links enables the framework's platform browser integration. External browser launch/page load and Windows runtime were not verified locally. See `docs/reviews/job-browser-actions.md`.

## Authenticated build triggering

- TDD red: HTTP tests failed for the missing build API; background model tests failed for the missing builds module; widget/session tests failed for the missing desktop service and action. Review tests reproduced accepted direct-API unsafe paths and proxy-routing crumb headers before their fixes.
- Loopback fixtures verify exact encoded POST paths and Basic tokens, 201/202 acceptance, explicit HTTP failure, refused redirects, anonymous crumb/cookie sessions, crumb 404, malformed/oversized/truncated preparation, invalid/reserved headers, lost responses and actual POST timeout without automatic replay. Injected vault tests verify current credential replacement, genuine absence and storage failure preventing anonymous fallback.
- Widgets/session tests verify accessible activation and Enter, one in-flight request, identity-scoped progress/results, acceptance-triggered refresh, unchanged targets on selection changes and responsive cooperative Quit. Native startup injects build services; smoke stays isolated from credential/build access.
- Formatting, strict all-target/all-feature Clippy, full tests and clean production coverage pass: 4723/4723 regions, 336/336 functions and 3166/3166 lines (100% each), without exclusions. Both real macOS native smoke tests pass. Branch coverage is not measured.
- External Jenkins, Windows runtime and actual project-token/parameterized submission remain unverified or outstanding; see `docs/reviews/authenticated-build-trigger.md`.

## Native desktop alerts and sounds

- TDD red: missing settings/payload and worker APIs, missing widgets and desktop service failed first. Review tests reproduced disappearing warnings and XML-forbidden payload characters before their fixes.
- File/widgets verify default-off upgrade, independent sound persistence, malformed-section rejection and save rollback. Payload tests cover bounds, Unicode/control sanitation, identity text and Windows XML/audio. Worker tests cover explicit authorization, fresh send checks, both bounded queues, overflow feedback, invalidation, failure/panic and shutdown. Desktop tests verify accepted-event delivery while hidden, no replay, preference-only saves, permission/test controls and visible errors.
- Clean full suite and actual macOS window/tray smoke plus signed-bundle query-only permission pass. Shipping-source coverage is 5241/5241 regions, 380/380 functions and 3578/3578 lines (100% each), with no source exclusions. Formatting and strict all-target/all-feature Clippy pass. Branch coverage is not measured.
- The native adapter is tested unbundled without prompts/banners, and an isolated signed test bundle queries real OS authorization. The actual Settings UI was rendered with injected permission state and inspected in `docs/screenshots/desktop-alerts.png`; the temporary preview was removed. No Jenkins, user settings or credential data was accessed by this preview.
- Full Windows GNU cross-check stopped in aws-lc-sys for missing MinGW GCC; an adapter-only Windows target check of exact source copies and real platform dependencies passed. This is not full-app or runtime proof. Positive visible/audible OS presentation remains unverified. See `docs/reviews/native-desktop-alerts.md`.

## Rich build history and details

- TDD red: read tests failed for missing provenance fields and pure presentation tests failed for the missing details module. Review regressions reproduced the timestamp-label error and lost upstream build number before correction.
- HTTP/DTO fixtures verify one bounded snapshot request with last-build causes/culprits, null/missing metadata and unrelated action tolerance, known-type failures, and negative/null/zero/u64-boundary estimates. Pure tests verify scheduled UTC timestamps, unavailable/out-of-range data, reported duration arithmetic, running/stale/missing snapshots, literal/control-safe bounded descriptions, source-order deduplication/list caps and upstream identity retention.
- Widgets verify visible history, Enter disclosure without refresh, per-job state, unchanged raw values after acknowledgement and status tooltips. Actual expanded light/dark fixture windows were inspected and retained as `docs/screenshots/build-details-light.png` and `build-details-dark.png`; preview sources were removed. No user settings, credentials or external controllers were used.
- Formatting, strict all-target/all-feature Clippy, clean full suite and macOS smoke pass. Shipping-source coverage: 5534/5534 regions, 404/404 functions and 3766/3766 lines (100% each), with no exclusions. Branch coverage is not measured. Windows/runtime and live Jenkins remain unverified in this cycle.
