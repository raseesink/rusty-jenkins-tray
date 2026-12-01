## 1. Release source checks

- [ ] 1.1 Add failing cases to the dual-platform release fixture for source changes during build and after release writes. Verify all releases and Git operations use fixtures.
- [ ] 1.2 Bind the source verifier in both scripts to the original commit and call it at each release-write transition. Run the entire fixture suite and verify completed outputs survive refusal.
- [ ] 1.3 Document the operator behavior and run script syntax checks, strict OpenSpec validation and the production coverage gate.

## 2. Review

- [ ] 2.1 Review the ordering and error propagation around each write, add regressions for findings and record the verification results.
