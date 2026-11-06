# Saved server restart context review

## Evidence before implementation

The reported data loss was not reproduced. The new process-separated regression passed against the existing implementation: actual desktop widgets saved a server, Quit completed, and a fresh test process loaded and displayed it in Settings. Both the default resolver (given an isolated OS configuration root) and an explicit target were exercised; the reload child ran from another working directory. Tests acquire the real per-settings OS ownership guard, verify persisted state matches accepted desktop state, and do not write user settings or contact Jenkins.

Read-only inspection of the real default macOS settings file in the previous cycle found one server, zero selected projects and a modification date of 2026-11-05. That is evidence of persistence, not proof of which application state the user saw after restart.

The failing monitor regression established a separate presentation gap: a saved server with zero selected projects was absent before refresh and during job search. The new card shows its saved name/address and explains that project selection in Settings is required. It does not fabricate build health or change configuration.

## Review findings and fixes

1. **Monitored action priority.** The first implementation put saved-server cards before monitored jobs. An existing acknowledgement regression caught an action being pushed below the initial viewport. Render monitored jobs first and saved-server guidance afterward in the same scroll area. The complete desktop-shell test suite now passes without weakening the acknowledgement regression.
2. **Child execution evidence.** A successful process exit alone could silently mean a renamed exact test filter ran no tests. Require the child harness to report one passing test, in addition to successful exit and its save/reload assertions.
3. **Report and filter independence.** Expanded the monitor regression to retain the saved server before a report, with a report under an unmatched search, and alongside monitored jobs after clearing search. Accepted configuration remains unchanged.

## Verification limits

The process regression uses production UI, path resolution, persistence and instance-guard code with fake polling/tray boundaries. It does not launch `cargo run` and automate physical native clicks; macOS previously denied Apple Events access to System Events. The user's original native scenario is therefore not claimed reproduced or fixed as a storage defect. The known UI omission is fixed. No persistence schema, path or write behavior changed.

Windows runtime and the actual default Windows profile still require Windows execution. Native macOS smoke uses in-memory fixtures and cannot establish persistence by itself. The fixture now includes an unselected server to exercise native rendering of the saved-server state.

## Final checks

`cargo fmt --all -- --check`, strict all-target/all-feature clippy, the full test suite and `bash scripts/coverage.sh` pass. Final production coverage is 100% for lines, functions and regions with no exclusions. Native macOS foreground/background window/tray smoke passes. The app-only light screenshot was inspected: monitored jobs retain their original position and actions; with two fixture jobs the new saved-server card lies below the initial viewport, so that screenshot is not offered as visual proof of the card itself.
