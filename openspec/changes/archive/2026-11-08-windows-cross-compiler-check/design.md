## Context

See proposal.md. The pinned Rust 1.99.1 Windows GNU standard library is installed, but the earlier complete project check stops in AWS-LC's jitterentropy C build. The public upstream release API lists a macOS universal toolchain asset; no project source needs to leave the workspace to use it. The Windows Wgpu change has its own outstanding actual-runtime gates.

## Goals / Non-Goals

**Goals:** Type-check and lint real Windows project modules and tests using a reproducible local compiler prerequisite.

**Non-Goals:** Replacing Windows MSVC CI, executing Windows binaries on macOS, claiming native coverage, changing production behavior or retrying the rejected source push.

## Decisions

- Pin `llvm-mingw-20261104-ucrt-macos-universal.tar.xz` from the official mstorsjo/llvm-mingw 20261104 GitHub release. The upstream asset API reports 125261696 bytes and SHA-256 `66cbd5178c4a71b0d473e68ede172f8eb7d15d023e67f39201d0a69e21f6bf3c`. Verify before extraction and execution. Keep downloaded/extracted tools under ignored .toolchain, without system installation or quarantine/OS policy changes.
- Use the project's existing pinned Rust compiler/lockfile and actual `x86_64-pc-windows-gnu` target. Prepend the explicitly supplied compiler bin directory only in the check subprocess. The llvm-mingw GCC-compatible driver and archive tools provide cc-rs/AWS-LC's missing prerequisite. Keep command arguments quoted, including paths containing spaces.
- Add a small shell wrapper that validates its explicit toolchain argument and runs locked all-target/all-feature cargo check and strict Clippy. Do not add automatic downloads, fall back to a different target or silently skip dependencies. Compiler check failures remain failures.
- Existing failed full-project compilation is the red prerequisite evidence. Verify missing-toolchain rejection and shell syntax, then run actual full source checks. Do not invent tests that merely echo the wrapper commands or rerun native macOS coverage unless production source changes.

## Risks / Trade-offs

- Third-party toolchain bytes differ → size/SHA verification before extraction/execution.
- GNU/UCRT checking mistaken for MSVC runtime verification → label the evidence precisely and preserve every Windows runtime/package/coverage gate.
- A real source error appears after C compilation → retain the compiler diagnostic and fix it with an appropriate regression before claiming green source validation.

## Migration Plan

Commit plan, verify/install owned tools, add/check the explicit wrapper and run full cross-target gates; commit implementation, review evidence/command isolation, then archive this no-delta technical cycle. No application migration or global toolchain registration.
