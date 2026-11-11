# Hosted platform verification

Technical implementation: `6c697cf`, 2026-11-07, macOS arm64.

## Authoritative initial failures

Authenticated read-only inspection of
[run 42386960492](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/42386960492)
at `feb5090d9459f822d03eb27654b09bbc7377ab31` establishes:

- macOS formatting/Clippy pass; ordinary tests stop at
  delayed_post_times_out_as_uncertain_without_replay, whose 140 ms elapsed bound
  races a server sleeping 150 ms. No hosted macOS coverage/package success is
  established by that run.
- Windows formatting/Clippy, ordinary tests and disposable native credential
  smokes pass. Instrumented native foreground/background desktop smokes fail in
  under a second with the shipping redacted Window error. Coverage reporting and
  extracted release packaging do not complete. The underlying backend cause is
  not established by that error alone.

The failure logs are retained in ignored `target/ci-latest-failed.log`. These
outcomes supersede prior statements that remote execution was entirely unknown;
they do not establish success of the newer publisher/window-icon source.

## Fixture and diagnostic review

The held-response tests first failed to compile against the missing fixture.
The server now records an actual POST and holds its response until explicitly
released. The caller must return Uncertain while the response is still held;
normal release then checks the listener for replay. A finite five-second fixture
watchdog prevents an ignored HTTP timeout from hanging indefinitely; that path
would fail the expected result/held-response assertion rather than count as a
successful timeout. The production client timeout and one-shot policy are unchanged.

Ownership sets the stop flag, releases the response channel and joins the server
on ordinary completion or assertion unwind. Both run and queue cancellation are
exercised; an additional review test checks cleanup before any client connects.
Normal joins surface fixture panics. Drop avoids a second panic during unwind.
The initial sandboxed test invocation could not bind loopback; the full suite
outside that restriction passes.

The harness-free native probe runs only with explicit --probe. It uses the same
eframe Glow renderer and isolated tray dependency, prints initialization progress
and closes through the normal event loop. It loads no application settings,
credentials or controllers and changes no trust store. Backend error detail is
emitted only by this controlled test; shipping errors remain redacted. The CI
step runs only after a Windows job failure with a two-minute step limit. It does
not continue, skip or replace the failed quality/native/coverage gate. No renderer
compatibility workaround is justified until its actual output is inspected.

## Local quality evidence

All 24 HTTP tests pass after the fixture change, including admitted POST timeout,
no-replay and active assertion-unwind cleanup. Ordinary native-probe invocation
reports explicitly not requested. Explicit macOS --probe initializes the renderer,
creates the isolated tray and closes successfully.

The full current all-target/all-feature instrumented macOS suite, three desktop
native smokes and signed-bundle alert permission query pass. Strict production
coverage remains 9,265/9,265 lines, 969/969 functions and 14,060/14,060 regions,
without source exclusions or threshold changes. Branch coverage is not measured.
Formatting and strict all-target/all-feature Clippy pass. Logs:
`target/hosted-held-response-green.log`, `hosted-renderer-probe-macos.log` and
`hosted-verification-macos-coverage.log`. The review-only preconnection cleanup
regression changes no production source and is verified separately.

Hosted current-revision results and actual Windows initialization diagnosis remain
pending; do not archive this technical investigation or the publisher change based
on this local checkpoint.

## Current hosted run

Reviewed commits were pushed to the dedicated branch
`codex/hosted-platform-verification-20261107`, without updating the remote default
branch. The exact tested revision is
`959010f2733eeb07818401cfd43ec1e574e30898`.
[Run 42392834786](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/42392834786)
was confirmed in progress, with Windows job `128463836106` and macOS job
`128463836245` both installing cargo-llvm-cov at the last observation. This is a
live-run checkpoint, not successful validation. Re-query that exact run/job state
before waiting or interpreting its result; do not restart merely because this
record is old. Later documentation-only commits are not the tested head SHA.

The run includes the reviewed publisher and status-window-icon production source.
Ordinary Windows publisher tests can establish actual unsigned rejection and
PowerShell execution; ignored signed-release fixture tests still need independent
public pins and matching signed archives. Nothing in this run provisions public
release trust or changes a certificate store.

## Terminal result and next revision

Re-query on 2026-11-08 confirms run 42392834786 is terminal with failure on
both platforms. Both ordinary suites, formatting, Clippy and disposable native
credential tests passed. Both coverage steps failed at native desktop smokes;
neither job established aggregate coverage or completed release packaging.
The macOS prepared-bundle smoke passed, while both loose smokes failed.

The Windows failure-only probe now establishes a concrete backend limitation:
`OpenGL(PainterError("egui_glow requires opengl 2.0+. "))`.
This is a renderer initialization failure, independent of smoke phase timing.
Do not claim that causal smoke progression fixes Windows initialization.
Full failed-job output is retained in ignored
`target/hosted-42392834786-failed.log`.

The evidence-driven-native-smoke cycle at implementation revision `125df4f`
addresses skipped fixture stages and sampled animation frames, with a separate
review fix preventing initial background hiding and watchdog shutdown from
counting as later lifecycle evidence. Its local and hosted gates are tracked in
`docs/reviews/evidence-driven-native-smoke.md`. A changed-revision run must retain
its exact revision and handle; this terminal old run needs no further waiting.

The locally reviewed smoke revision is
`3e919f6603bdd447730e4b8ff0f050737bee7e2e`. A push to the existing dedicated
`codex/hosted-platform-verification-20261107` branch was rejected by automatic
approval review because this thread did not establish authorization to export
the repository to that destination. No changed-revision push or run occurred.
Keep hosted validation pending rather than associating the old run with this fix.

## Approved current handoff

Read-only inspection on 2026-11-08 confirms `raseesink/rusty-jenkins-tray` is
PRIVATE, owned by authenticated user `raseesink`, with ADMIN permission. Supplying
that previously missing destination-trust evidence to automatic review approved
the same dedicated verification-branch push. No unanswered question was treated
as consent, and the remote default branch was not updated.

The push succeeded at exact revision
`1aa140c80542aaa712dfb75e393af97dea98afbb`.
[Run 42429993736](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/42429993736)
is confirmed in progress. This includes the causal native smoke fix, Windows
Wgpu policy, session/theme work and Windows toast activation source. It supersedes
the blocked-handoff checkpoint, not the terminal failure of old run 42392834786
at `959010f2733eeb07818401cfd43ec1e574e30898`. Follow this exact new handle before
claiming hosted success, restarting anything or closing platform/publisher gates.

## Hosted macOS result at 1aa140c

Job `128576569097` in run 42429993736 completed successfully. Its retained log
(`target/hosted-42429993736-macos.log`, downloaded from the completed-job logs API)
confirms ordinary tests, native credential smoke, full instrumented suite, four
native desktop tests and signed-bundle alert permission query pass. The native
desktop tests include the real owned two-process reopen handoff. Strict coverage
is 9,470/9,470 lines, 997/997 functions and 14,357/14,357 regions (100% each),
without source exclusions or threshold changes. This supersedes the previous
hosted macOS native-smoke failure for this exact source revision.

Development packaging and upload also pass. The non-expired private artifact
`RustyJenkinsTray-macos-dev` has id `13596563693`, size 16,971,327 bytes and API
digest `sha256:5ebeb8b2cc624132b16e4ca6bd8291ed46d322362e13bc1d0bb31aee9ef8cb84`.
It is a development artifact, not a publisher-approved/notarized public release.
The fixture screenshot artifact `desktop-smoke-macos-latest` has id `13596229966`,
size 169,502 bytes and API digest
`sha256:5f5fc648afdf06d00543456e6503f2dc0d473f9f419ebf60ba4ec843beacc640`.

The actual hosted light/dark captures were downloaded and inspected: readable
embedded typography, grouped cards, distinct light/dark surfaces and labelled
status/actions render as intended. Retained copies:
`docs/screenshots/hosted-1aa140c/macos-light.png` and `macos-dark.png`.
These are viewport captures, not proof of menu-bar pixels, notification clicks
or physical OS focus.

## Terminal Windows result at 1aa140c

Authoritative inspection on 2026-11-11 confirms Windows job `128576569310`
completed with failure at 2026-11-08T01:02:20Z. Ordinary tests, strict Clippy,
native credential tests and all three instrumented desktop smokes pass, including
foreground/background window/tray and the owned two-process reopen handoff.
The separate Wgpu probe initializes its renderer and tray successfully. This
supersedes the prior hosted OpenGL initialization failure for this revision.

The failure is the unchanged strict coverage threshold: 9,603/9,629 lines
(99.73%), 1,018/1,021 functions (99.71%) and 14,561/14,595 regions (99.77%).
`alerts/native/windows.rs` misses 26 lines, 3 functions and 33 regions;
`desktop/instance/activation.rs` misses one region. All other production files
report 100%. Windows package contract/build/extraction/upload steps are skipped;
they have not passed in this run. Retained downloaded log:
`target/hosted-42429993736-windows.log`.

Actual Windows light/dark viewport captures were inspected and retained beside
the macOS images as `docs/screenshots/hosted-1aa140c/windows-light.png` and
`windows-dark.png`. Both show readable embedded fonts, grouped cards and the
intended theme/status controls. Artifact `desktop-smoke-windows-latest`, id
`13598017468`, is 184,326 bytes with SHA-256
`6400240252f8e65b001ac26884c6fe04b4364e24dc1138735e26bfba976a71d9`.
These do not prove toast clicks, native tray pixels or physical focus.

Next: `windows-callback-lifetime-verification` exercises actual WinRT event-token
ownership and injected failures, makes the settings-resolution error regression
portable, and retains detailed coverage reports. Keep the renderer and toast
activation changes open until their own coverage/package/click gates pass.
