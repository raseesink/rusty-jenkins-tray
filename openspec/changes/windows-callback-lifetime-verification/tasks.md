## 1. Native lifetime regressions

- [x] 1.1 Add failing Windows event-source tests, then refactor shared add/remove ownership; verify actual WinRT registration, failed add/remove, ticket retirement before removal and one-time removal on Drop with Windows tests and full source checks.
- [x] 1.2 Make invalid settings-handoff resolution tests portable and retain text/JSON coverage diagnostics in CI; verify portable tests and failure-preserving shell behavior.

## 2. Review and platform acceptance

- [x] 2.1 Pass formatting, strict Clippy, complete local/native suite and unchanged 100% production lines/functions/regions; review ownership and diagnostic exit status, fix findings and commit review evidence.
- [ ] 2.2 Execute actual Windows/macOS hosted gates and inspect exact-revision reports and captures; verify strict coverage and extracted Windows package, retaining separate pending positive toast-click/publisher/session requirements.
- [ ] 2.3 Verify no main-spec behavior changed, archive this technical change and commit only after its required gates pass; reassess parent renderer and toast changes against their own remaining evidence.

## 3. Hosted coverage follow-up

- [ ] 3.1 Reproduce the two missing Windows regions from the hosted reports. Exercise duplicate-marker success and lock-acquisition rejection in the library test binary and forward the native adapter's registration result directly. Run the unchanged local and hosted gates for the follow-up revision.
