#!/usr/bin/env bash
set -euo pipefail

cargo llvm-cov clean --workspace
cargo llvm-cov --all-targets --all-features --locked --no-report
cargo llvm-cov --test desktop_shell --all-features --locked --no-report -- --ignored
cargo llvm-cov --test native_alerts --all-features --locked --no-report -- --ignored
cargo llvm-cov report --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100
