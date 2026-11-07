## 1. Local compiler and real project checks

- [x] 1.1 Verify the pinned upstream asset length/SHA-256, unpack only into ignored workspace tooling and record the compiler version; confirm no global installation or source export occurred.
- [x] 1.2 Add an explicit-toolchain local check wrapper, verify shell syntax and missing-tool rejection, then pass the actual project's locked Windows GNU all-target/all-feature check and strict Clippy or retain actionable compiler findings without claiming success.

## 2. Review and archive

- [x] 2.1 Review checksum provenance, argument quoting, subprocess-only environment and actual source/target/results; fix issues and commit review evidence while preserving actual Windows runtime and native coverage gates.
- [x] 2.2 Archive the completed no-delta technical step and commit; update renderer/publisher/roadmap evidence with exact check scope and remaining requirements.
