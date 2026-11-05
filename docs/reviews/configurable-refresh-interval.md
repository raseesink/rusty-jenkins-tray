# Configurable refresh interval review

Reviewed range/type validation, old-document compatibility, strict unknown-field behavior, atomic save/publication, interval/notification changes together, completion-relative monotonic scheduling and native Settings layout.

## Findings and fixes

- Initial session assertions used empty activity, which could not prove retained history. The regression now creates an actual new-build event and verifies it survives a failed save and successful retry alongside the project acknowledgement.
- Added a failed-save check at the Desktop boundary: committed configuration, report, effective tray and refresh count stay unchanged. The Settings draft remains retryable.
- The editor test now enters a value through the actual labelled text widget before keyboard activation of Save, and verifies typing alone performs no write.

No unresolved implementation defects were found. The notification-only optimization compares intervals, preventing simultaneous event/interval changes from leaving the worker on its old schedule. Strict older executables reject the new optional field; rollback instructions explicitly explain removing that field.

## Verification

All three requirements across `refresh-preferences` and `selected-job-polling` have implementation and test evidence. `tests/refresh_preferences.rs` covers both older file versions, read-only opening, lower/upper bounds, invalid JSON types/ranges, persistence/restart, widget validation, no-op replacement avoidance, retry and controller draft isolation. `tests/desktop_shell.rs` proves disk-before-worker publication, no refresh on invalid/failed/unchanged saves, simultaneous notification edits and retained policy/activity. `tests/selected_job_polling.rs` verifies the real default 15-second timer, idle wake after a changed interval, one-second automatic repeats, opaque revisions, completion timing and existing coalescing/non-overlap. Saturating delay boundaries are also tested directly.

Formatting, strict Clippy and strict OpenSpec change validation pass. The full default suite passes 217 tests. Clean combined coverage passes 220 executions including real macOS desktop/tray and signed query-only notification smoke: 5698/5698 regions, 415/415 functions and 3899/3899 production lines (100% each), with no production-source exclusions. The strengthened review tests also pass independently and under coverage. Branch coverage is not measured.

Inspected `docs/screenshots/refresh-interval.png` from an actual temporary fixture Settings window; its source was removed. No real Jenkins server, user configuration, credentials or delivered native notification was used. Windows runtime and live Jenkins remain unverified.
