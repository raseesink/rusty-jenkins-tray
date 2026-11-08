# Evidence-driven native smoke review

Implementation: `125df4f`; review date: 2026-11-08, macOS arm64.

The fixture now advances through logical stages only after the preceding stage
has supplied its required evidence. Delayed first callbacks and elapsed-time
jumps cannot skip Refresh, Hide, Open or screenshot requests. Its fixture-only
animation clock selects the first unobserved frame. Production sessions continue
to use real elapsed time; the fixture proves native installation of all eight
frames, while portable timing tests prove ordinary animation scheduling.

Review traced each evidence source. Screenshot bits are set only after a native
callback successfully saves the image. Frame bits come from the last successful
tray installation, not merely a requested update. Clean-close evidence requires
closed state without a desktop error. The twenty-second watchdog requests normal
shutdown but preserves missing evidence, and the final masks remain `ff3f` for
foreground and `ff7f` for background. Tests remove each required bit individually
and assert failure.

Two review findings are fixed with regressions: an initially hidden background
window must not count as the later Hide action, and watchdog shutdown at stage
four must not count as a successful reopen. Hide/reopen bits now require their
specific logical stages. No settings, credentials, controller traffic, normal
animation behavior, source exclusions or coverage thresholds change.

The failure-only renderer probe now runs on both hosted OS jobs, retaining a
two-minute limit and the failed gate outcome. Old hosted run 42392834786 is
terminal: ordinary suites and vault checks pass on both platforms; both native
coverage steps fail. Windows explicitly reports missing OpenGL 2.0+ support.
This cycle does not claim to fix that separate renderer compatibility issue.

The original full gate passed every test and all three actual native desktop
smokes but found one uncovered region: the optional no-action path after a
logical transition. The new sequencer only enters stages 1–4, all of which have
an action. Review replaced that unreachable optional path with an explicit
invariant instead of fabricating an impossible fixture state to cover it.

After that fix, formatting, strict all-target/all-feature Clippy and the complete
instrumented suite pass. Actual foreground, background and prepared signed-bundle
native smokes pass, as does the signed-bundle notification permission query.
Strict production coverage is 9,291/9,291 lines, 971/971 functions and
14,101/14,101 regions (100% each), without exclusions or threshold changes.
The complete gate log is `target/evidence-native-smoke-coverage.log`.

Reviewed revision: `3e919f6603bdd447730e4b8ff0f050737bee7e2e`. Hosted submission
to the existing verification branch was rejected by automatic approval review;
no new run exists. The final archive task remains open until the requested
hosted handoff is resolved. Local test success does not establish hosted success.

Positive publisher-signed verification, public delivery, actual login sessions
and notification presentation/activation remain separate unverified requirements.

## Hosted handoff resolved

The local prescribed gates and review above are complete. On 2026-11-08, new
read-only evidence established that the configured remote is the authenticated
account's own private repository with ADMIN permission. Automatic review then
approved the same verification-branch push, which succeeded at
`1aa140c80542aaa712dfb75e393af97dea98afbb`. Exact new handle:
[run 42429993736](https://github.com/raseesink/rusty-jenkins-tray/actions/runs/42429993736),
confirmed in progress. The earlier terminal failure remains run 42392834786 at
`959010f2733eeb07818401cfd43ec1e574e30898`.

This resolves the final handoff/archive task for this local technical fix. It is
not a successful hosted gate claim; Windows renderer, publisher and activation
changes retain their own pending actual-platform requirements.
