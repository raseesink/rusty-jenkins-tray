## 1. Portable decoding

- [x] 1.1 Add original-format fixture regressions for settings, nested jobs, secrets and notices; record failure before implementation.
- [x] 1.2 Implement bounded typed decoding, validated identity conversion and protected credential/build-option extraction; pass focused happy/default/BOM and rejection regressions.

## 2. Validation and review

- [x] 2.1 Verify malformed/duplicate/unknown input, URL escapes, count/byte limits and redacted failure/Debug behavior; pass formatting, strict clippy and the full 100% line/function/region/native smoke gate.
- [x] 2.2 Review source-format fidelity, secret ownership, identity collisions and side-effect boundaries; fix findings with regressions and commit review evidence.
- [ ] 2.3 Document API/limitations and next desktop import step, sync and validate main specs, archive the change and commit.
