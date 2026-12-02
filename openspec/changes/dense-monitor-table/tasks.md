## 1. Release baseline

- [x] 1.1 Run the unmodified release app against isolated 50-, 250- and 1,000-job fixtures and record native hidden and visible CPU/RSS, sustained polling, scrolling and sorting timings, and fixture screenshots in the benchmark report.

## 2. Layout and shared monitor behavior

- [x] 2.1 Add failing checks and implement the shared three-layout preference. Verify default and legacy settings, per-file restoration, failed saves, and layout changes using observed data.
- [x] 2.2 Share monitor filtering and count matching jobs. Verify Problems only, search, group disclosure, raw status and the match count across the three layouts.
- [x] 2.3 Implement the dense Table with pinned headers, controller scope and stable date-aware sorts. Verify keyboard and mouse controls, group identity, narrow sizing, missing dates, and stable ties in both directions.
- [x] 2.4 Reuse existing job details and actions and keep targets and focus attached to jobs during refresh and reorder. Verify the behavior with a focused row, duplicate names and an open action or detail.

## 3. Performance and acceptance

- [x] 3.1 Investigate measured tray repaint or offscreen work and apply justified changes. Verify polling cadence, native tray actions, build animation and notification behavior with the applicable tests.
- [ ] 3.2 Rerun the release fixture at all three job counts and compare native CPU/RSS, sustained polling, scrolling and sorting with the baseline. Capture light and dark screenshots at regular and narrow sizes.
- [ ] 3.3 Run the repository verification gates and document macOS and Windows runtime or cross-build results and remaining platform limitations. Complete OpenSpec verification and record the disposition of each requirement.
