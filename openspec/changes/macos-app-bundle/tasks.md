## 1. Bundle implementation

- [ ] 1.1 Capture failing packaging tests for metadata/layout, numeric versioning, bad inputs, existing/racing destinations and staging cleanup; implement staged signing/publication until they pass.
- [ ] 1.2 Capture failing launch-option/output/identity tests; implement explicit smoke paths and runtime bundle validation while preserving ordinary startup and fixture isolation.
- [ ] 1.3 Add and run an actual macOS signed-bundle smoke from an unrelated working directory; verify metadata/signature, runtime identity, external captures and clean native lifecycle.

## 2. Verification

- [ ] 2.1 Pass the full suite, native smoke, 100% shipping Rust line/function/region coverage including packager CLI/native helpers, formatting, Clippy and strict OpenSpec validation.
- [ ] 2.2 Add macOS development-bundle CI artifacts and runtime instructions, record release/Windows/native-alert limits and reassess notification integration.
