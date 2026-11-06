## 1. HTTPS reproduction and implementation

- [ ] 1.1 Add a portable local TLS fixture and failing tests for signed metadata/artifact success, credentials isolation, unsafe/approved redirects, body/status/encoding bounds, TLS failures, cancellation and timeouts; verify red-before-code evidence.
- [ ] 1.2 Implement dedicated strict client, bounded metadata reads/shared budget and streaming verified artifact transfer; verify the real HTTPS regressions pass without public network requests.

## 2. Validation and review

- [ ] 2.1 Document options, redirect/root trust and unwired runtime behavior; run fmt, strict clippy, all tests and 100% production line/function/region/native smoke gates.
- [ ] 2.2 Review/fix transport-policy and cleanup findings with regressions and commit evidence; sync/archive specs and reassess background update-service integration.
