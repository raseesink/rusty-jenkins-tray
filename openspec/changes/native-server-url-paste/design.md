## Context

See proposal.md. The pinned eframe 0.37.0 declares `clipboard = ["egui-winit/clipboard"]`; with defaults disabled and no clipboard feature the adapter falls back to app-local text. Normal Cargo graph inspection confirms no arboard backend. Existing server TextEdits already handle egui paste events.

## Goals / Non-Goals

**Goals:** Restore framework-provided clipboard integration; prevent feature regressions; verify external OS text reaches server drafts through the actual adapter on this Mac.

**Non-Goals:** Custom paste buttons, clipboard polling, overriding keyboard shortcuts, persistence bug fixes or claiming automated Cmd+V/window reproduction without OS automation permission.

## Decisions

- Enable eframe `clipboard`, preserving the existing minimized feature set. Let the pinned framework handle native shortcuts and errors.
- Check the normal Cargo dependency graph rather than merely parsing the feature declaration. Add an egui-winit dev dependency with defaults disabled and no clipboard feature, so tests can use the actual adapter without masking the production omission.
- An ignored macOS regression compares externally copied fixture text against `State::clipboard_text` and injects its paste event into real server widgets. Save and restore prior clipboard text; do not print it. This proves the OS adapter-to-draft path but not synthesized physical keyboard delivery. UI automation is currently denied by macOS Apple Events policy.
- Portable widget regressions cover both fields and lack of automatic persistence. Preserve 100% production coverage; no production logic beyond feature selection is required.

## Risks / Trade-offs

- Native regression temporarily changes the clipboard → explicit ignored test and best-effort text restoration; preserve an existing image using framework image access where possible. Non-text/non-image clipboard formats cannot be fully restored by this test.
- Windows backend is configured but requires Windows runtime evidence; macOS results cannot prove it.

## Migration Plan

Rebuild the app or rerun `cargo run`; running old executables retains the bug. Settings formats remain unchanged.
