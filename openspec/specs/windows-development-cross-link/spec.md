# Windows development cross-link

## Purpose

Detect Windows linker errors from a macOS development checkout using a matched Rust and LLVM toolchain.

## Requirements

### Requirement: Link Windows development executables on request

The macOS cross-check command SHALL offer an explicit link mode using the provided llvm-mingw compiler and archiver and the pinned Rust x86_64 Windows LLVM target. The mode SHALL run locked all-target and all-feature source checks and strict Clippy, then link the desktop executable and all test targets without executing Windows binaries. Missing tools SHALL fail before invoking Cargo. Any check or link failure SHALL propagate. The default invocation SHALL retain the existing source-only GNU check.

#### Scenario: Link with matching toolchains

- **WHEN** a maintainer selects link mode with the pinned Rust LLVM target and llvm-mingw tools installed
- **THEN** the Windows x64 development executable and test executables are linked under Cargo's target directory

#### Scenario: Report a link failure

- **WHEN** Cargo fails to link a Windows development target
- **THEN** the command exits with a failure for that step
