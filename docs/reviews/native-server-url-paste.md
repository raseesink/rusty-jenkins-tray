# Native server URL paste review

## Reproduction and fix

Before correction, the normal application graph lacked arboard and the real egui-winit clipboard adapter could not read an externally seeded macOS clipboard URL. The same ignored native test passed after enabling eframe's `clipboard` feature. Focused Server URL and Server name widget paste tests pass and verify that paste does not write settings automatically.

No custom clipboard reader, key handler or production text-field change was needed. The new dev egui-winit dependency disables default features and enables no clipboard feature, so it cannot mask a missing production clipboard dependency. The dependency-graph regression explicitly excludes dev edges. Cargo.lock records the new platform clipboard dependencies.

## Review

Checked normal-versus-dev feature activation, native test input privacy, clipboard restoration, draft-only behavior and platform limitations. The native assertion uses a fixed failure message rather than printing unexpected clipboard contents. The AppleScript wrapper preserves the full clipboard record on both normal return and child-test failure; this was exercised during the failing reproduction and passing verification. No additional production defect was found during review.

## Validation and limits

- Formatting and strict all-target/all-feature clippy pass.
- Full `scripts/coverage.sh` passes, including native macOS window/tray/background smoke: 100% production lines, functions and regions, with no exclusions.
- `osascript scripts/test-macos-clipboard.applescript "$PWD"` passes against the actual native adapter and Server URL widget.
- A physical Command+V in a running window was not automated: macOS denied Apple Events access to System Events. The native adapter reproduction and fix are established separately from that unverified physical-key path.
- Windows native clipboard execution still requires a Windows host.

Next cycle: reproduce repo-run Save server → quit → restart, inspect actual saved state and explain/fix any apparent loss. Read-only inspection found a default macOS settings document last modified 2026-11-05 with one persisted server and zero selected projects; it did not establish which screen the user saw after restart. No user settings were changed by this investigation.
