## 1. Establish and enforce the transport boundary

- [x] 1.1 Add failing tests for typed client construction and the real private-root, unknown-issuer, and hostname-mismatch outcomes.
- [x] 1.2 Implement typed transport options and migrate all builder callers. Verify explicit proxy routing, redacted errors, and existing no-redirect and one-shot action behavior.

## 2. Review and finalize

- [x] 2.1 Run formatting, strict Clippy, complete tests with strict coverage, and the three pinned Jenkins profiles on the native Windows host.
- [x] 2.2 Review the change, fix findings, document platform evidence, sync the spec, and archive the change.
