## Context

The project's local compiler toolchain targets Windows UCRT with Clang. GNU Rust source checks work with it, but the GNU Rust link requires GCC archives that are absent on this host.

## Goals / Non-Goals

Build Windows development artifacts on macOS and catch dependency link failures. Native Windows runtime and release coverage use the existing MSVC desktop gate.

## Decisions

- Add an optional second argument, `--link`, after the compiler directory. The original argument form still checks the Windows GNU source. Link mode selects the Windows LLVM target and uses the compiler's explicit Clang driver.
- Scope Cargo's compiler, archiver and linker settings to the selected target and the script process. Preflight the two local driver paths before invoking Cargo.
- In link mode, run the source and Clippy checks before building the desktop binary and using Cargo's no-run test build. Verify the actual x64 PE headers and the toast probe registration in the linked test executable.
- Keep provisioning outside the script. The pinned Rust distribution supplies the additional standard library component.

## Risks / Trade-offs

Cross-linked output establishes dependency linking. Native execution, Microsoft runtime packaging and measured Windows coverage remain separate acceptance checks.
