## 1. Credential boundary

- [x] 1.1 Write failing tests for validation/redaction, normalized save/load/replace/delete, isolated controllers, corrupt payloads, backend/entry failures and authenticated/anonymous client behavior; record the red run.
- [x] 1.2 Implement explicit native providers, zeroizing credential/payload/client buffers and the vault-to-client bridge; verify deterministic injected-store and real HTTP tests pass.

## 2. Verification

- [x] 2.1 Add and invoke a disposable native secure-store round-trip smoke test and configure macOS/Windows CI to invoke it; record actual host results and platform limits.
- [x] 2.2 Run formatting, Clippy, all deterministic tests, 100% line/function/region coverage and strict OpenSpec validation; document integration/lifecycle ownership and the next polling cycle.
