## 1. Monitor keyboard interaction

- [ ] 1.1 Write failing widget regressions for refresh shortcuts, repeat/release/extra-modifier rejection and simultaneous button deduplication; implement intent collection and existing-worker dispatch until these pass.
- [ ] 1.2 Write failing search focus/query preservation/Escape regressions with platform modifier events, both themes and 640x420 window; implement stable search focus and discoverable platform hints until these pass.
- [ ] 1.3 Verify hidden/unfocused/quitting, Settings/About, existing/new job dialogs and same-frame navigation/hide/quit suppress shortcut effects, preserve non-search Escape handling, and leave settings/report/activity unchanged with focused widget regressions.

## 2. Validation and review

- [ ] 2.1 Document shortcuts, run formatting and strict Clippy, full tests, 100% production lines/functions/regions and native smoke; retain and inspect native light/dark fixture captures.
- [ ] 2.2 Review input consumption, modifier semantics, navigation precedence and lifecycle interactions; fix findings, rerun affected checks and record the review before spec sync/archive.
