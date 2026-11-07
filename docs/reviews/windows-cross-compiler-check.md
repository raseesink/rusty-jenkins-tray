# Complete local Windows source-check review

Wrapper implementation: `4b01c6a`, reviewed 2026-11-08 on macOS arm64.
The check ran against source revision
`e93e8694c55a43d4e3499431b658b4e03a56dd99`; no Rust source, tests, manifest,
lockfile or Rust toolchain selection changed during this technical cycle.

## Prerequisite and provenance

The previous complete Windows check failed in AWS-LC's jitterentropy C build at
missing `x86_64-w64-mingw32-gcc`; its log remains
`target/windows-renderer-crosscheck.log`. Read-only upstream release API inspection
identified the macOS universal asset in the official mstorsjo/llvm-mingw 20261104
release. Downloaded bytes matched the upstream length 125261696 and SHA-256
`66cbd5178c4a71b0d473e68ede172f8eb7d15d023e67f39201d0a69e21f6bf3c`
before extraction or execution. Archive containment validation checked all 7849
entries and symlink/hardlink destinations within the expected toolchain root.

The compiler is Clang 23.1.5 at LLVM revision
`392dfff97d29b59d77e5cac6d4b6ef2585fe7117`, targeting
`x86_64-w64-windows-gnu`. Download and extraction remain under ignored .toolchain.
No system installation, global tool selection, OS security attribute change or
project source export occurred.

## Commands and observed result

With the workspace's pinned Rust 1.99.1 environment, ran:

```sh
bash scripts/check-windows-from-macos.sh "$PWD/.toolchain/llvm-mingw-20261104-ucrt-macos-universal/bin"
```

The wrapper's actual commands both pass:

```sh
cargo check --target x86_64-pc-windows-gnu --all-targets --all-features --locked
cargo clippy --target x86_64-pc-windows-gnu --all-targets --all-features --locked -- -D warnings
```

The live process exited zero. Complete log:
`target/windows-complete-crosscheck.log`. Unlike the earlier publisher-only
scratch check, this checks the full real project and all its Windows test targets,
including Wgpu startup policy, native Authenticode adapter and Windows alert code.
It does not execute those tests.

## Review and verification limits

Review traced the explicit compiler path, quoted arguments, repository working
directory and target-scoped compiler/archive/linker environment. The wrapper has
no downloader, uploader, target fallback, test skip or failure suppression.
`set -euo pipefail` retains check/Clippy failure. Bash syntax checks and real
missing-argument, extra-argument and missing-tool invocations pass their expected
rejection checks, including a tool directory containing spaces. No unresolved
wrapper defect was found.

Production Rust is unchanged. The last complete macOS/native production gate
still measures 9345/9345 lines, 977/977 functions and 14164/14164 regions (100%
each); this tool-only cycle does not rerun it or claim a new coverage result.
Cross-target checking is not Windows execution, MSVC linkage, native coverage,
positive publisher verification or extracted-package runtime proof. Existing
renderer/publisher/native-smoke changes remain open. Notification activation and
actual login-session/visible-alert evidence also remain incomplete.
