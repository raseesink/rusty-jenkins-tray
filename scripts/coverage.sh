#!/usr/bin/env bash
set -euo pipefail

tests=(cargo llvm-cov --all-features --locked --no-report)
report=(cargo llvm-cov report)
output=target/coverage

if [[ $# == 1 && $1 == --intel-macos ]]; then
    if [[ $(uname -s) != Darwin ]] || ! /usr/bin/arch -x86_64 /usr/bin/true; then
        printf 'Intel coverage requires macOS with x86_64 execution available.\n' >&2
        exit 1
    fi
    export CARGO_TARGET_DIR="$PWD/target/coverage-intel-macos/build"
    export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR"
    export CARGO_LLVM_COV_TARGET_DIR="$CARGO_TARGET_DIR/llvm-cov-target"
    export CARGO_LLVM_COV_BUILD_DIR="$CARGO_LLVM_COV_TARGET_DIR"
    output=target/coverage-intel-macos/report
    tests+=(--target x86_64-apple-darwin --coverage-target-only)
    report+=(--target x86_64-apple-darwin)
elif [[ $# != 0 ]]; then
    printf 'Usage: bash scripts/coverage.sh [--intel-macos]\n' >&2
    exit 2
fi

rm -rf -- "$output"
cargo llvm-cov clean --workspace
"${tests[@]}" --all-targets
"${tests[@]}" --test desktop_shell -- --ignored
"${tests[@]}" --test native_alerts -- --ignored
mkdir -p "$output"
"${report[@]}" --json --output-path "$output/report.json"
"${report[@]}" --text --output-dir "$output/text"
"${report[@]}" --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100
