# Windows native renderer review

Implementation: `7a2026a`, 2026-11-08. Actual Windows execution is pending.

## Behavior and TDD

The production launcher and isolated opt-in initialization probe now share one
compile-time platform renderer policy: Wgpu on Windows and Glow on macOS.
Windows alone enables eframe's Wgpu feature. There is no CI-only renderer,
driver installation or retry after partial event-loop/service initialization.
The existing window-error redaction and service ownership paths are retained.

The launch-policy regression first failed to compile against the missing policy
(`target/windows-renderer-red.log`) and then passed
(`target/windows-renderer-green.log`). It asserts the expected platform renderer
at the actual launch boundary for ordinary/smoke and foreground/background modes.
Review added an assertion that each injected renderer failure releases settings
ownership. That regression passes separately after the full production gate.
The Windows-specific expected policy still requires execution on Windows.

## Review findings and dependency scope

The diagnostic probe previously hard-coded Glow; it now calls the shipping
policy, so a future Windows failure diagnoses the renderer actually selected by
the application. Ordinary probe invocation still exits without initializing a
desktop. Explicit local invocation successfully initializes Glow, creates its
isolated tray and closes (`target/windows-renderer-macos-probe.log`).

Lockfile comparison finds 36 added packages and no removed or changed existing
package versions. `cargo tree --locked --target aarch64-apple-darwin -i wgpu`
prints no dependency path. The pinned egui-wgpu implementation uses normal native
adapter selection; this change adds no forced software adapter or environment
override. Backend initialization and static-CRT release/extracted-package
behavior must be checked on Windows, including any runtime graphics dependencies.

Production UI, native tray updates, screenshot callbacks, smoke evidence masks,
worker shutdown and settings identity paths are unchanged. No unresolved local
source-review defect was found; no renderer compatibility result is inferred
from policy enum assertions.

## Local evidence and outstanding gates

Formatting, strict all-target/all-feature Clippy and the full instrumented macOS
suite pass, including foreground/background/prepared signed-bundle native smokes
and the signed-bundle notification permission query. Strict production coverage
is 9,294/9,294 lines, 972/972 functions and 14,104/14,104 regions (100% each),
without exclusions or threshold changes. Branch coverage is not measured.
Log: `target/windows-renderer-macos-coverage.log`.

The full Windows GNU cross-check was attempted and stopped in AWS-LC at missing
`x86_64-w64-mingw32-gcc` (`target/windows-renderer-crosscheck.log`). It does not
establish Windows compilation or runtime success. No Windows machine/session is
available through this workspace's tools, and the prior GitHub push rejection
remains unresolved; no source export was retried and no new hosted run exists.

Tasks 2.2 and 2.3 remain open: actual Windows native/probe/full-coverage and
extracted static-CRT package evidence must precede spec synchronization/archive.
The earlier smoke cycle and publisher verification retain their separate pending
gates. Positive publisher fixtures, public signing/delivery, actual login sessions
and positive notification presentation/activation are still required elsewhere.

## Complete source cross-check follow-up

On 2026-11-08, a verified workspace-local llvm-mingw compiler removed the earlier
AWS-LC compiler prerequisite failure. The actual complete project at source
revision `e93e8694c55a43d4e3499431b658b4e03a56dd99` passes locked all-target/
all-feature Windows GNU cargo check and strict Clippy. This supersedes the
earlier missing-compiler limit for source checking only. It does not execute
the Windows policy tests or establish native rendering, coverage or packaging.
Tasks 2.2 and 2.3 remain open. See
`docs/reviews/windows-cross-compiler-check.md` and `docs/windows-cross-check.md`.

## Renderer and packaged startup verified

The isolated Windows Wgpu window and tray probe passed at `6147c54` in
run 42978901985. The follow-up `ca2dc3d` does not change renderer selection,
package assembly or smoke logic. The isolated macOS Glow probe also passed
locally. The automated renderer initialization failure test verifies
redacted reporting and release of the resolved settings-ownership guard.

[Hosted run 45842448247](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/45842448247)
passed Windows foreground and background native smoke, strict 100% coverage
and the static-CRT release ZIP smoke from an extracted path. Both native
package captures are retained with its exact checksums and report counts.
The Windows renderer requirement and its scenarios are now in the main
desktop tray spec.

- [Hosted package and coverage evidence](windows-callback-lifetime-verification.md#hosted-acceptance-complete)
