## 1. Typed session diagnostics

- [ ] 1.1 Write failing tests for bounded ordered history, fixed metadata/events and aggregate counts; implement the closed-event journal and report formatter until tests pass.
- [ ] 1.2 Write failing desktop tests for revision filtering, terminal failure deduplication, cancellation and shutdown observations; wire collection and verify them.

## 2. About and explicit copy

- [ ] 2.1 Write failing widget tests for About metadata, monitor/Settings return, continued monitoring and explicit clipboard requests; implement the About page and navigation until they pass.
- [ ] 2.2 Verify Hide/Quit cleanup and protected draft/confirmation dismissal with regression tests, and document scope and privacy limits.

## 3. Integration and review

- [ ] 3.1 Run formatting, strict all-feature Clippy and the full native coverage gate with 100% lines/functions/regions; capture and inspect a native About preview without real user settings.
- [ ] 3.2 Review privacy, boundedness and lifecycle behavior; fix findings with regression tests, record evidence and repeat affected checks.
- [ ] 3.3 Sync and strictly validate the completed specification, archive the change, and update the roadmap with the next cycle and outstanding platform limits.
