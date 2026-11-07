## Context

See proposal.md. Native startup and the isolated probe explicitly select Glow. Cargo enables only eframe's Glow renderer. The application does not use custom OpenGL drawing or renderer handles. Native smoke screenshots use egui's renderer-independent callback. Launch tests already inject an eframe launch boundary, allowing verification of the exact startup options without substituting the native integration tests.

## Goals / Non-Goals

**Goals:** Remove the Windows modern-OpenGL driver dependency using the pinned framework's native renderer; retain all existing runtime and verification behavior.

**Non-Goals:** Installing drivers, adding a graphics settings UI, retrying a partially created application with a different backend, changing macOS rendering, claiming software/hardware compatibility without actual execution, or treating a unit-tested renderer enum as proof of native rendering.

## Decisions

- Add Wgpu support only to Windows dependency features, retaining the common Glow feature and the pinned eframe version. Select Wgpu on Windows at compile time and Glow elsewhere. Wgpu's native Windows backends avoid the observed OpenGL limitation. Retaining macOS Glow bounds regression risk and avoids expanding its renderer stack unnecessarily. A CI-only backend override was rejected because the shipped executable must support the same environment as its smoke tests.
- Use normal framework adapter selection, with no environment overrides, test-only renderer or forced software adapter. If the actual Windows gate establishes another compatibility issue, investigate that concrete error before introducing special adapter policy.
- Expose a small platform renderer policy through the native module so the isolated diagnostic probe uses the same selection as production. Tests assert both platform policy choices and inspect actual launch options in foreground/background and smoke/ordinary launches. Compile-time platform selection remains authoritative; user configuration cannot silently change it.
- Keep shipping initialization failures redacted and preserve the existing owned worker cleanup. Do not retry run_native after failure: ownership of application services and the OS event loop makes implicit fallback unsafe. The isolated probe retains explicit opt-in backend detail.
- Keep every smoke evidence bit and unchanged 100% line/function/region requirements. Local macOS passes and a Windows cross-check are prerequisites, not substitutes for actual Windows native foreground/background, extracted package and instrumented coverage results. Remote submission still requires the separately pending export approval.

## Risks / Trade-offs

- Larger Windows dependency graph/build and executable size → keep features target-scoped, update the lockfile deliberately and validate the static-CRT extracted package.
- Wgpu initialization/screenshot/hidden-window behavior differs → execute unchanged native smokes and inspect real light/dark captures on Windows before archive.
- The hosted Windows machine may have additional graphics limitations → retain exact failure diagnostics; do not skip or weaken gates.
- No currently authorized remote source export → implement/review local work and retain an open Windows execution task until actual evidence is available.

## Migration Plan

No settings or credentials migration. Commit planning; write failing platform/launch regressions; implement target features and policy; run local quality/native/coverage and available cross-checks; review/fix and commit. Complete actual Windows gates before syncing the delta and archiving. Rollback is a code/dependency reversion, not a settings rewrite.
