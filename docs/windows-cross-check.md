# Local Windows source checks from macOS

This checks the real project's Windows GNU source and tests on macOS. It does
not run Windows code, establish native coverage, verify an MSVC build, or replace
the actual Windows native and extracted-package gates.

The known-good compiler prerequisite is the official
[llvm-mingw 20261104 release](https://github.com/mstorsjo/llvm-mingw/releases/tag/20261104):

- Asset: `llvm-mingw-20261104-ucrt-macos-universal.tar.xz`
- Length: 125,261,696 bytes
- SHA-256: `66cbd5178c4a71b0d473e68ede172f8eb7d15d023e67f39201d0a69e21f6bf3c`
- Compiler: Clang 23.1.5, target `x86_64-w64-windows-gnu`

Keep the downloaded archive and extracted directory under ignored `.toolchain/`.
Verify the length and SHA-256 before unpacking or executing it. Do not install it
globally, remove OS security attributes, or replace another existing toolchain.
The check command never downloads tools or uploads project source.

After preparing that compiler and the pinned Rust toolchain, run from this checkout:

```sh
export CARGO_HOME="$PWD/.toolchain/cargo"
export RUSTUP_HOME="$PWD/.toolchain/rustup"
export PATH="$CARGO_HOME/bin:$PATH"
rustup target add x86_64-pc-windows-gnu
bash scripts/check-windows-from-macos.sh "$PWD/.toolchain/llvm-mingw-20261104-ucrt-macos-universal/bin"
```

If using a normal Rust installation, omit the workspace-specific CARGO_HOME,
RUSTUP_HOME and PATH setup. The repository still selects its pinned compiler.

The explicit tool directory must contain the target GCC-compatible compiler and
archive driver. Missing arguments/tools fail before cargo runs. The script changes
directory to the repository and sets target-scoped compiler/archive/linker values
only in its subprocess. It runs locked all-target/all-feature `cargo check` and
strict Clippy for `x86_64-pc-windows-gnu`, with no fallback or skipped dependency.
Its exit status remains a failed check if either command fails.

The UCRT cross toolchain is a source-check prerequisite here. The Windows release
pipeline remains MSVC with its configured static CRT and requires its own actual
build, extracted executable/native smoke, credential checks and strict coverage.
