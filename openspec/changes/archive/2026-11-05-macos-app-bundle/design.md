## Context

The loose executable already has real native tray/window smoke and full Rust coverage. Modern macOS UNUserNotificationCenter wrappers require a bundled, signed process; ad-hoc signing suffices for development. The locally built executable declares macOS 11.0 in its Mach-O load command. See proposal.md for motivation.

## Goals / Non-Goals

Create and verify an initial development bundle without changing normal monitoring or credential identity. No Developer ID signing/notarization, installer, universal-binary build, custom application artwork, Windows installer identity or native-alert delivery in this step. Windows desktop checks remain intact.

## Decisions

- Add a bundle-app Rust CLI and reusable packaging boundary. Keep Cargo's default-run pointing at the existing app. Require an input file and unused .app destination; offer standard --help. Read bounded Mach-O headers and load commands using Goblin/scroll, requiring 64-bit arm64/x86_64 executable images with an LC_MAIN entry in executable file-backed data, including each image of conventional fat containers. Preserve executable permissions when copying. A regression showed that codesign accepts a magic-number-only file, so signing is not executable validation. Review also reproduced overflow in Goblin full-image VM-entry arithmetic; bounded command parsing with checked segment ranges avoids that unnecessary processing.
- Use tempfile staging beside the destination. Build Contents/MacOS and Resources plus a static-schema Info.plist: org.rustyjenkinstray.app, Rusty Jenkins Tray, APPL, Cargo-derived numeric core version, macOS 11.0 declaration and Retina capability. No user data or settings are included.
- Seal the stage with /usr/bin/plutil, /usr/bin/codesign --sign - and strict signature verification, using argument arrays rather than a shell. Inject the signer/tool boundary for failures; native smoke exercises real tools. Capture backend diagnostics and return fixed errors.
- Publish on macOS using rustix renameat_with(NOREPLACE), which maps to exclusive rename, so even a racing destination is preserved. Other hosts can exercise layout via injected signing; actual macOS signing requires macOS tools. Use ordinary non-replacing directory rename behavior on Windows. No overwrite/force mode.
- Add --require-bundle runtime validation using safe Foundation NSBundle access on macOS, with deterministic validation tests for absent/wrong/expected identity. Other platforms report an unmet macOS bundle requirement. The explicit native smoke verifies Foundation sees the actual bundled process identity.
- Add --smoke-output DIR, valid only with --smoke. Create its directory before launch and pass owned paths into screenshot callbacks. Preserve target/ as the existing default. This allows a packaged process to run from an unrelated working directory and keeps captures out of the bundle.
- Extend native-inclusive coverage with an ignored macOS bundle smoke that packages the test-built executable, verifies published metadata/signature, runs it with --require-bundle and an absolute output path, and checks clean fixture shutdown/captures. CI also builds an ad-hoc development bundle artifact on macOS.

## Risks / Trade-offs

- Ad-hoc signing establishes development identity, not trusted distribution or Gatekeeper acceptance on another machine. Release signing/notarization remains required.
- The declared macOS baseline follows current build metadata; older macOS versions and Windows execution are not established by local smoke.
- Signing tools and filesystem failures can prevent packaging; the old destination is never removed and private staging cleans up on ordinary failure paths.
- Stable identity is a prerequisite, not evidence of notification authorization or visible alert delivery.

## Migration Plan

No settings or vault migration. Existing cargo run and --smoke remain valid. New bundles are published only to unused destinations; rebuilding requires a new output path or explicit removal of a known build artifact by its owner.
