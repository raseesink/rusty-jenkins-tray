# Disposable real Jenkins acceptance review

## Executed scope

Real Jenkins LTS **2.580.2** ran on **macOS arm64**, using verified project-local
Temurin **25.0.5+8** and the pinned WAR digest in
`tests/fixtures/jenkins-runtime.json`. No Docker daemon, system Java installation,
user settings, native vault or production Jenkins instance was used.

The explicit ignored integration test passed these real-controller stages:

1. Owned loopback `/rjt/` startup, exact version and unique display-name identity.
2. Anonymous/API-token core-job discovery and snapshots, never-built state,
   friendly-name fields, and rejection of an invalid token.
3. Missing-crumb and missing-session-cookie rejection, followed by successful
   production anonymous crumb/cookie submission and observed successful completion.
4. API-token build submission with CSRF enabled and observed failed completion;
   build timing/URL/cause and success/failure history metadata were checked.
5. Production JenkinsSource/Poller through an isolated mock vault, selected-only
   reads and pre-cancelled polling without another job read.
6. Numbered abort through the production client, then observed `ABORTED` state.
7. Anonymous cancellation of an observed blocked queue ID, then observed queue
   absence without a fabricated completed build.
8. Intentional assertion unwind while a new long-running build is active,
   followed by removal of the owned child/process group, listener and home.

`/tmp/live-jenkins-final.log` records the final explicit run. Its fixed intentional
panic message is an expected caught cleanup probe; the test result is **passed**.
Raw controller logs and API tokens remained in the temporary home and were
removed. Runtime downloads remain in ignored `.toolchain/jenkins` for reuse.

## TDD and review findings

- `/tmp/live-preflight-red.log` shows missing runtime implementation before the
  preflight/acceptance boundary existed. Default tests now verify absent inputs,
  absent files and mismatched digest without launching Java.
- The first real run found an unavailable Jenkins bootstrap setter. The fixture
  was corrected and now writes an early fixed failure marker rather than waiting
  out the full readiness deadline after an init error. The failed controller's
  temporary home was verified removed before the next launch.
- A real completion observation exposed asynchronous history publication. The
  harness now waits for both terminal build state and the relevant history
  reference instead of assuming they appear in one response. No production
  client contract was weakened and no application source correction was needed.
- Review found the initial cleanup probe ran only after builds had finished.
  It now starts another long-running build, proves its child/process group are
  live, deliberately unwinds the owner, and verifies both disappear afterward.
- Process cleanup accepts only the child owned by this test. Unix uses its new
  process group; Windows uses taskkill tree termination. Readiness checks child
  liveness and a unique temporary-home marker before test writes; no
  external controller URL/PID can be supplied.
- The explicit manual workflow has a parsed/validated macOS/Windows matrix,
  pinned Java/WAR setup and digest validation. It has not run on a connected
  Windows runner, so it is configuration evidence only.

## Verification

Formatting, strict all-target/all-feature Clippy, default preflight and explicit
real-controller acceptance pass. The full all-target/all-feature suite and native smoke gate pass. The strict
production report is **100% lines (8,119), functions (851), regions (12,366)**,
with no production exclusions. Evidence is in `/tmp/live-cycle-coverage.log`;
preflight and Clippy logs are `/tmp/live-reviewed-preflight.log` and
`/tmp/live-final-clippy.log`. This is macOS-host production coverage, not Windows
execution or coverage of every test-helper branch.

## Remaining evidence

This proves one core-job controller version and the executed macOS environment.
Folder/multibranch/organization plugins, encoded branch identities, broader
versions/permissions, Windows runtime, actual login/notification presentation,
notification activation and signed public release delivery remain open. Existing
HTTP fixtures continue to verify malformed/timeout/destination/no-replay cases
that successful real-controller runs do not establish.
