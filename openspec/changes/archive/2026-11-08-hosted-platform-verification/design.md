## Context

See proposal.md. Run 42386960492 at feb5090 fails macOS test delayed_post_times_out_as_uncertain_without_replay on a 140 ms wall-clock assertion; Windows passes the ordinary suite/vault smoke but both instrumented desktop smokes return the redacted Window error. Current application source has additional reviewed publisher/window-icon work not present in that run. GitHub access is authenticated; local macOS full/native coverage passes.

## Goals / Non-Goals

**Goals:** Establish robust timeout/no-replay evidence and diagnose hosted native initialization using exact revision/job evidence.

**Non-Goals:** Weakening timeouts/coverage/native gates, skipping smokes, changing production renderer policy without a separate spec, public release/signing provisioning or default-branch merging.

## Decisions

- Hold the server response behind an explicit release channel and record request admission. Require uncertain return while that response is still held, then release and check the listener for replay. Retain finite request/socket/fixture watchdogs and join owned fixture threads on success and unwind. This proves the property causally instead of comparing adjacent 140/150 ms wall-clock timers.
- Add a harness-free, explicitly invoked test executable using the same pinned eframe Glow renderer and viewport basics. Ordinary test invocations do not start a GUI. Its controlled empty app closes after initialization; failure prints the framework error only in this isolated test, which never loads application settings, credentials or controllers. Shipping errors remain redacted. Run the probe on hosted Windows only after job failure, keeping the original failure intact.
- Push committed work to a dedicated codex verification branch to trigger the existing push matrix. Record exact head SHA and live run/job handles; poll those handles rather than starting duplicate runs. Never equate successful setup, compilation, ignored tests or diagnostics with the full/native coverage/package gate.
- Keep separate outstanding gates explicit. A renderer diagnosis can complete this technical investigation without establishing publisher trust, GUI presentation or a signed release. If the probe establishes a production compatibility gap, plan that change separately and leave this verification task active until the evidence is recorded.

## Risks / Trade-offs

- Fixture waits become hangs → finite watchdogs and a release/join owner on unwind.
- Diagnostic invocation hides original failure → failure-only step, preserve the failed quality gate and upload existing artifacts as before.
- Old CI results misattributed to new code → retain run URL, head SHA and actual step outcomes.
- Hosted graphics differ from developer desktop → diagnose actual backend failure; do not guess an OpenGL fix or claim all Windows machines are unsupported.

## Migration Plan

No application schema/runtime migration. Commit planning, implement test/CI changes, review and validate locally, then trigger the dedicated branch. Record actual hosted outcome before archive; no main spec delta is needed.
