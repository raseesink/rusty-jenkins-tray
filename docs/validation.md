# Validation record

## Build status core

- TDD red: `cargo +stable test --offline` failed with E0432 for missing BuildResult, BuildStatus, and aggregate before implementing the library.
- Green: six integration tests passed, including the full seven-by-seven severity pair matrix and all activity flag combinations.
- Coverage on macOS arm64, Rust 1.99.1, cargo-llvm-cov 0.9.1: 48/48 regions, 3/3 functions, 21/21 lines (100% each), no source exclusions. Branch coverage is not measured.
- CI configured for macOS and Windows, not yet run remotely.
- Review added mixed-case coverage for every result and server-grouping invariance: seven tests pass after review; production coverage totals remain unchanged. See `docs/reviews/build-status-core.md`.
