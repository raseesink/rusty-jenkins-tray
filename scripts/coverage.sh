#!/usr/bin/env bash
set -euo pipefail

rm -rf -- target/coverage
cargo llvm-cov clean --workspace
cargo llvm-cov --all-targets --all-features --locked --no-report
cargo llvm-cov --test desktop_shell --all-features --locked --no-report -- --ignored
cargo llvm-cov --test native_alerts --all-features --locked --no-report -- --ignored
mkdir -p target/coverage
cargo llvm-cov report --json --output-path target/coverage/report.json
cargo llvm-cov report --text --output-dir target/coverage/text
cargo llvm-cov report --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100
