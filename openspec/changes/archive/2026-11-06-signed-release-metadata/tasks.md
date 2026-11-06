## 1. Authentication and validation

- [x] 1.1 Add failing tests for real signed manifests, byte tampering, trust-key rejection, strict schema/freshness, version precedence and all supported target/artifact boundaries; record red-before-code evidence.
- [x] 1.2 Implement bounded domain-separated strict Ed25519 verification and immutable validated metadata using documented dependencies; verify targeted tests pass and invalid input exposes only fixed error categories.

## 2. Contract and quality gates

- [x] 2.1 Document exact signing bytes, schema/example, trust/freshness policies and incomplete integration; verify docs against executable fixtures.
- [x] 2.2 Run fmt, strict clippy, all tests and 100% production line/function/region coverage including native macOS smoke; record platform limits.

## 3. Review and closeout

- [x] 3.1 Review security/version/platform/error boundaries, fix findings with regressions and commit; sync/archive the spec and reassess update transport/delivery prerequisites.
