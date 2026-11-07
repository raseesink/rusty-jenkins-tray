#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "Usage: bash scripts/check-windows-from-macos.sh /path/to/llvm-mingw/bin" >&2
    exit 2
fi

compiler_bin=$(cd -- "$1" && pwd)
for tool in x86_64-w64-mingw32-gcc x86_64-w64-mingw32-ar; do
    if [[ ! -x "$compiler_bin/$tool" ]]; then
        echo "Missing Windows cross-compiler tool: $tool" >&2
        exit 2
    fi
done

project_root=$(cd -- "$(dirname -- "$0")/.." && pwd)
cd -- "$project_root"
export PATH="$compiler_bin:$PATH"
export CC_x86_64_pc_windows_gnu="$compiler_bin/x86_64-w64-mingw32-gcc"
export AR_x86_64_pc_windows_gnu="$compiler_bin/x86_64-w64-mingw32-ar"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$compiler_bin/x86_64-w64-mingw32-gcc"

"$CC_x86_64_pc_windows_gnu" --version
cargo check --target x86_64-pc-windows-gnu --all-targets --all-features --locked
cargo clippy --target x86_64-pc-windows-gnu --all-targets --all-features --locked -- -D warnings
