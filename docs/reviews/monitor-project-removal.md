# Monitor project removal review

Reviewed saved controller/job identity, persistence-before-publication, draft isolation, redacted errors, stale revisions, notification invalidation and accepted build work. Inspected the actual fixture-window capture in `docs/screenshots/monitor-removal.png`.

## Findings and fixes

- Strengthened the identity regression: both controllers now select the same encoded nested relative job path. Removing one must preserve the other, even while its controller has unsaved editor drafts.
- The build HTTP fixture could inherit nonblocking mode from its listener on macOS. Explicitly restore blocking mode on accepted sockets before applying the read timeout, so partial request arrival does not cause a spurious WouldBlock failure.

## Verification

All four delta requirements and their scenarios have implementation and regression evidence: `tests/monitor_removal.rs` proves exact identity, no-op writes, saved missing choices and storage rollback; the six removal tests in `tests/desktop_shell.rs` prove keyboard activation, disk-before-refresh, immediate report/tray pruning, stale-result rejection, retry, worker failure, unavailable/quitting controls, Settings re-selection, silent baselines, retained activity, accepted build completion and invalidation of queued alerts. The implementation reuses the single ConfigStore transaction and existing settings publication path, as designed. No Jenkins or vault mutation is added by removal.

Formatting, strict Clippy and strict change validation pass. The default suite passes 212 tests. Clean combined coverage passes 215 test executions including real macOS native window/tray and signed-bundle/query-only notification smoke. Production totals are 5605/5605 regions, 408/408 functions and 3822/3822 lines (100% each), with no production-source exclusions. Branch coverage is not measured.

No unresolved findings for this change. Windows runtime, live Jenkins, positive notification presentation and broader application parity remain unverified; these local results do not establish them.
