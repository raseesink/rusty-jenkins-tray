# Desktop keyboard access review

## Delivered behavior

The original MainForm_KeyUp handles F5; the Rust monitor now supports plain F5
and platform Command/Ctrl+R through the existing background refresh/revision
boundary. Command/Ctrl+F focuses stable Search jobs without replacing its query.
Plain Escape clears focused search and releases focus. Recognized nonrepeated
key-down events are consumed; releases, repeats, other modifiers and ordinary
editing/navigation events remain outside shortcut dispatch.

Admission checks both before event collection and after rendering prevent hidden,
unfocused, quitting, Settings/About and existing/new job-dialog interactions from
refreshing or taking focus. Same-frame navigation/hide/quit wins. Find takes
precedence over clear when both appear in a frame. Simultaneous direct refresh
shortcut/button intents share one dispatch. No new settings or job-write path is
introduced.

## Review finding and correction

The initial shortcut admission guard also blocked the enabled Refresh button
while a job dialog was open. A widget regression reproduced the failure (zero
refreshes instead of one). Button refresh now retains its existing behavior while
the dialog continues to suppress keyboard refresh/find. The button and shortcut
still deduplicate, and navigation/hide/quit still takes precedence.

Inspection of egui's focus handling showed Escape releases focus before app
rendering. Collection therefore uses prior-frame search focus, without adding a
second focus state in Desktop. Real widget tests verify clear and focus release,
non-search Escape, modified Escape and find/clear precedence.

## Evidence

- Failing tests before implementation: `/tmp/keyboard-red.log`.
- Failing review regression: `/tmp/keyboard-review-red.log`.
- Six keyboard widget tests pass, including both platform modifier representations,
  mixed/Shift/Alt modifier rejection, repeat/release rejection, direct refresh
  deduplication, same-frame navigation, existing/new credential-backed options
  and abort/queue dialogs, and minimum-size search focus in both themes.
- The full desktop suite passed before the review fix; final full gate below
  includes the reviewed code.
- Formatting and strict all-target/all-feature Clippy pass.
- Native macOS light/dark screenshots are retained as
  `docs/screenshots/keyboard-access-light.png` and `keyboard-access-dark.png`.
  Both were inspected and show the search focus outline; the dark capture also
  shows the caret. The native fixture injects a raw keyboard event and focused
  window input, and asserts search ownership. This proves native rendering with
  synthetic input, not physical-key automation or Windows runtime behavior.
- Full all-target/all-feature tests and native smoke pass, including signed
  bundle execution and permission query. After supplementing the pre-existing
  temporary-acknowledgement regression to cover alert availability both ways,
  the aggregate report is **100% lines (8,084), functions (848), regions (12,309)**,
  with no production exclusions. Logs: `/tmp/keyboard-coverage.log`,
  `/tmp/keyboard-alert-availability-cov.log`, `/tmp/keyboard-final-report.log`.
  The script's first threshold report identified that missing region; the
  supplemental regression and final strict threshold report both pass.

## Remaining limits

Physical keyboard/macOS window-manager behavior and Windows runtime require
platform testing. Existing live Jenkins, notification activation, release trust
provisioning/signing and delivery gaps remain on the roadmap. Claim plugin
integration remains excluded by the user's decision.
