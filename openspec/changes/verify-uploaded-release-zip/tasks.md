## 1. Upload verification

- [ ] 1.1 Add dual-platform release fixture cases for wrong or unavailable upload metadata and verify that they fail before implementation.
- [ ] 1.2 Fingerprint the completed ZIP and verify the corresponding draft attachment on both platforms. Run the entire manual release fixture suite.
- [ ] 1.3 Document the GitHub CLI requirement and recovery procedure. Run script syntax checks, strict OpenSpec validation and the macOS production coverage gates.

## 2. Review

- [ ] 2.1 Review the write ordering, metadata parsing and recovery behavior. Add regressions for findings and record verification results.
