## 1. Durable theme control

- [ ] 1.1 Write failing tests for old-file defaults/no rewrite, valid restart, malformed values, unchanged saves, save failure and legacy preference replacement; implement the optional strict configuration field and store setter until those tests pass.
- [ ] 1.2 Write failing actual-widget/lifecycle tests for startup restoration, keyboard change, failed/suspended save rollback, storeless behavior and preference-only monitoring isolation; implement the checkbox transaction and reconciliation until those tests pass at minimum window size in both themes.

## 2. Verification and review

- [ ] 2.1 Pass formatting, strict Clippy, full native macOS suite and unchanged 100% production line/function/region coverage; record results and remaining Windows/publisher limitations.
- [ ] 2.2 Review failure publication, import ownership, startup palette and monitoring preservation; fix findings with regressions, document and commit review.
- [ ] 2.3 Sync the verified theme delta into main specs, verify both requirements/scenarios, archive and commit; update the next-cycle assessment without closing unrelated pending platform work.
