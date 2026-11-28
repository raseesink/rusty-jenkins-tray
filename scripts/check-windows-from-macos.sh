#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 || ( $# -eq 2 && ${2-} != --link ) ]]; then
    echo "Usage: bash scripts/check-windows-from-macos.sh /path/to/llvm-mingw/bin [--link]" >&2
    exit 2
fi

target=x86_64-pc-windows-gnu
compiler=x86_64-w64-mingw32-gcc
if [[ ${2-} == --link ]]; then
    target=x86_64-pc-windows-gnullvm
    compiler=x86_64-w64-mingw32-clang
fi

compiler_bin=$(cd -- "$1" && pwd)
for tool in "$compiler" x86_64-w64-mingw32-ar; do
    if [[ ! -x "$compiler_bin/$tool" ]]; then
        echo "Missing Windows cross-compiler tool: $tool" >&2
        exit 2
    fi
done

project_root=$(cd -- "$(dirname -- "$0")/.." && pwd)
cd -- "$project_root"
export PATH="$compiler_bin:$PATH"
target_key=${target//-/_}
cargo_key=$(printf '%s' "$target_key" | LC_ALL=C tr '[:lower:]' '[:upper:]')
export "CC_$target_key=$compiler_bin/$compiler"
export "AR_$target_key=$compiler_bin/x86_64-w64-mingw32-ar"
export "CARGO_TARGET_${cargo_key}_LINKER=$compiler_bin/$compiler"

windows_cargo() {
    # cc-rs checks these exact target names before the underscored aliases.
    env "CC_$target=$compiler_bin/$compiler" \
        "AR_$target=$compiler_bin/x86_64-w64-mingw32-ar" cargo "$@"
}

"$compiler_bin/$compiler" --version
target_args=(--target "$target")
all_targets=(--all-targets --all-features --locked)
windows_cargo check "${target_args[@]}" "${all_targets[@]}"
windows_cargo clippy "${target_args[@]}" "${all_targets[@]}" -- -D warnings
if [[ ${2-} == --link ]]; then
    windows_cargo build "${target_args[@]}" --all-features --locked --bin rusty-jenkins-tray
    windows_cargo test "${target_args[@]}" "${all_targets[@]}" --no-run
fi
