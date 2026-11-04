# Rusty Jenkins Tray

Rust reimplementation of [Jenkins Tray](https://github.com/zionyx/jenkins-tray), targeting macOS and Windows.

Currently a tested domain, tray-rendering, [Jenkins read-client](docs/jenkins-client.md), [persistent configuration](docs/configuration.md), [native credential](docs/credentials.md), [background polling](docs/polling.md), and [notification policy](docs/notifications.md) library, not yet a runnable tray application. See [the roadmap](docs/roadmap.md) for the remaining desktop and Jenkins work.

Install Rust using rustup; `rust-toolchain.toml` selects the exact compiler and components. Then:

```sh
cargo install cargo-llvm-cov --version 0.9.1 --locked
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --test credentials_native --locked -- --ignored
cargo llvm-cov --all-targets --all-features --locked --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100
```

If using the isolated tooling installed in this workspace, first set:

```sh
export CARGO_HOME="$PWD/.toolchain/cargo"
export RUSTUP_HOME="$PWD/.toolchain/rustup"
export PATH="$CARGO_HOME/bin:$PATH"
```

Coverage has no project-source exclusions. Line, region, and function coverage are enforced; this is not a branch-coverage claim. CI runs the same checks on macOS and Windows; configured jobs are not evidence of successful remote execution.

Each feature follows OpenSpec explore → propose → proposal commit → apply with failing tests first → implementation commit → review/fixes → sync/archive and review commit.
