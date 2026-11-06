# Native tray navigation review

## Delivered behavior

The native tray now offers Settings and About alongside Open Jenkins, Hide,
Refresh and Quit, matching the original TrayNotifier page shortcuts. Settings is
disabled without a settings store; a stale unavailable Settings action only
reveals the existing page. Page actions show/focus the same window without
creating services, saving settings or requesting refresh.

Tray and button navigation share a guard. Ordinary navigation dismisses unsent
job/removal/login confirmations, cancels uncommitted import inspection/preview
and clears sensitive credential/build-option drafts. Non-secret controller
drafts, report/search/activity, saved policy and accepted work remain owned by
the existing session. About's Back returns to its originating page; Settings
leaves About. Active or uncertain import commits keep Settings and their state
visible. Navigation after Quit is ignored.

## Review findings and fixes

1. The initial page-navigation return could drop a same-frame Quit or Hide
   request. Terminal requests are now honored before returning, while new job
   actions and direct refresh remain discarded.
2. Acknowledgement actions were applied inside the rendering closure rather than
   through the later navigation boundary. They now explicitly respect page
   navigation, preserving both temporary policy and durable settings.
3. The widget helper queues separate click steps. New same-frame regressions now
   inject raw accessibility events together in one frame. Against the unreviewed
   feature commit, both review regressions fail, including an unintended saved
   project acknowledgement. They pass against the reviewed implementation.
   The new Settings/build/stop/options/abort/queue precedence tests use the same
   explicit event injection.

## Evidence

- `/tmp/tray-nav-red.log`: initial missing-action failures before implementation.
- `/tmp/tray-nav-review-red.log`: both review findings reproduced with raw events.
- `/tmp/tray-nav-reviewed-tests.log`: six navigation widget/lifecycle tests pass; the additional public-import integration test also passes.
- Menu tests verify native IDs, labels and store-dependent enabled state.
- Import tests use a gated real settings commit to prove navigation does not
  abandon accepted work, and separately exercise uncertain-outcome retention and
  cancellation/discard of uncommitted inspection. A gated credential save and
  gated build test prove captured work survives navigation and completes.
- Native fixture Settings/About screenshots in light/dark themes are retained as
  `docs/screenshots/tray-{settings,about}-{light,dark}.png`; all four were inspected.
  The fixture uses isolated settings and synthetic monitoring data and dispatches
  page actions. Existing native smoke constructs the real menu. These checks do
  not claim physical menu selection or Windows execution.
- Formatting and strict all-target/all-feature Clippy pass.
- The complete all-target/all-feature suite and native smoke pass, including
  signed-bundle execution and permission query. The strict aggregate report is
  **100% lines (8,119), functions (851), regions (12,366)**, without production
  exclusions. Logs: `/tmp/tray-nav-coverage-final.log`,
  `/tmp/tray-nav-public-import-cov.log`, `/tmp/tray-nav-final-report.log`.
  The initial threshold report showed incomplete complementary coverage across
  unit/application test builds. An additional application-level test starts an
  import through public settings APIs, navigates before result publication and
  verifies normal completion, saved state and source preservation. The final
  strict threshold report passes after that supplemental test.

## Remaining scope

Windows runtime and physical platform interaction, live Jenkins compatibility,
notification activation and signed public release delivery remain open. Claim
plugin integration remains excluded. This cycle adds neither Jenkins writes nor
new OS registration/credential mutations.
