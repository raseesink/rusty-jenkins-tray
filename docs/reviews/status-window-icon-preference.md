# Status window icon preference

Implementation: `a3d49fa`, reviewed 2026-11-07 on macOS arm64.

The original TrayNotifier mirrors its tray frame when UpdateMainWindowIcon is
enabled; MainForm resets its static icon when disabled. JSON defaults false and
the older indexed-properties loader defaults true. Rust now persists this choice
and reports it in import preview instead of dropping it with a compatibility notice.
Preference replacement remains explicit. Existing Rust documents default off
without rewriting; malformed/null/duplicate values fail without replacing input.

Configuration/widget tests first failed for missing APIs. Command tests initially
needed their egui texture-output handling corrected; rerunning the corrected tests
with the new icon-command block removed demonstrated failure on missing icon
commands. The same tests pass with the implementation restored. Logs are retained
under ignored `target/window-icon-*-red.log` and `window-icon-*-green.log`.

Review confirms a separate window cache (uninitialized, default, or status/phase)
does not depend on tray installation success. Rendering occurs only when that key
changes. It uses the same effective acknowledgement-aware status and discrete
phase as the tray, retaining independent activity. Disabled state issues one reset,
idle phase stays stable and shutdown issues no new window icon work. Local-only
settings reconciliation preserves request revisions, history, saved acknowledgements
and queued alert admission. Failure rollback uses the existing single-writer atomic
store; no polling, native credentials or release trust configuration changed.

Tests cover all eight activity phases, repeated-frame suppression, tray failure,
disable/re-enable, hidden windows and Quit; a review regression adds idle stability
through About/Settings/hide and resumption when activity starts. Widget tests cover
minimum-size keyboard access, restart, no-op/suspended writes and failure rollback.
An accepted alert held at permission lookup still delivers after the new checkbox
changes. Both migration formats/defaults, preview and preference merging are tested.
No additional production defect was found during this review.

The full current macOS all-target/all-feature instrumented suite and three native
desktop smokes pass with the preference enabled in isolated native fixtures. The
signed-bundle permission query also passes. Strict production coverage passes:
9,265/9,265 lines, 969/969 functions and 14,060/14,060 regions, without exclusions
or lowered thresholds. Formatting, strict Clippy and strict change validation pass.
Log: `target/window-icon-coverage.log`. Branch coverage is not measured.

The installed winit 0.30.13 macOS WindowDelegate::set_window_icon implementation
is a no-op; the UI and docs explicitly preserve that limit. Native smoke is
lifecycle evidence, not Dock mutation or Windows taskbar-pixel evidence. Windows
visual/runtime verification of this new feature remains unproven. The publisher
verification change remains active with its separate Windows/signing-fixture gates.
