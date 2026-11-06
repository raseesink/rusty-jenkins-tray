## 1. Queue identity reads

- [x] 1.1 Add failing loopback HTTP tests for exact queue IDs, absent/null metadata, invalid types and request projection; verify the tests fail before implementation.
- [x] 1.2 Retain optional unsigned queue identity and request it without altering health/history; verify targeted read-client tests pass including zero and u64 boundaries.

## 2. Integration and review

- [ ] 2.1 Run formatting, strict Clippy, all-feature tests and the full 100% source coverage gate; record results and review findings in docs/reviews.
- [ ] 2.2 Update client documentation and roadmap to distinguish observed identity from cancellation; verify the spec and implementation agree before sync/archive.
