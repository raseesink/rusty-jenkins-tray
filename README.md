# Rusty Jenkins Tray

Rust reimplementation of [Jenkins Tray](https://github.com/zionyx/jenkins-tray), targeting macOS and Windows.

This project was initially vibe-coded in one shot with Codex Sol 6.2 (medium reasoning) using the [original prompt](prompts/initial-prompt.md).

A Rust desktop and native tray shell with [background polling](docs/polling.md), [Jenkins reads](docs/jenkins-client.md), [configuration](docs/configuration.md), [native credentials](docs/credentials.md) and [notification policy and opt-in native alerts](docs/notifications.md). See [desktop runtime instructions](docs/desktop.md) and [the roadmap](docs/roadmap.md) for remaining presentation, platform verification, actions and delivery work.

A signed [macOS development app bundle and unsigned Windows x64 portable ZIP](docs/packaging.md) can be packaged with the Rust commands. Hosted Windows CI built the static-CRT release, verified its ZIP and smoke-tested the extracted executable. Hosted macOS CI also passed development bundling. See the [platform verification record](docs/reviews/windows-native-renderer.md).

Settings includes explicit [launch-at-login controls](docs/startup.md) for the macOS app bundle and Windows executable. Registration is never enabled automatically.

[About and diagnostics](docs/diagnostics.md) identify the running build and let you explicitly copy a bounded memory-only report. A separate bounded journal beside settings keeps fixed lifecycle and monitoring failure observations across restarts without saving configuration or error text.

The [update controls](docs/updates.md) provide background startup/hourly/manual checks and explicit verified archive downloads for configured builds. About captures a chosen destination and release version, transfers in the background, and preserves existing files. Downloads can be cancelled and do not install the application. This checkout has no production update endpoint or publisher trust root, so development builds clearly report checks as unconfigured.

```sh
cargo run --locked
cargo run --locked -- --config /path/to/settings.json
cargo run --locked -- --background
cargo run --locked -- --smoke
```

Install Rust using rustup; `rust-toolchain.toml` selects the exact compiler and components. Then:

```sh
cargo install cargo-llvm-cov --version 0.9.1 --locked
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --test credentials_native --locked -- --ignored
bash scripts/coverage.sh
```

If using the isolated tooling installed in this workspace, first set:

```sh
export CARGO_HOME="$PWD/.toolchain/cargo"
export RUSTUP_HOME="$PWD/.toolchain/rustup"
export PATH="$CARGO_HOME/bin:$PATH"
```

In PowerShell, the equivalent workspace-local setup is:

```powershell
$env:CARGO_HOME = Join-Path $PWD '.toolchain/cargo'
$env:RUSTUP_HOME = Join-Path $PWD '.toolchain/rustup'
$env:PATH = "$env:CARGO_HOME/bin;$env:PATH"
```

Windows MSVC builds also require Visual Studio's C++ desktop build tools and a
Windows SDK. A Visual Studio installation without the C++ tools cannot link Rust
build scripts or this application; installing Rust alone is insufficient.

The local gate enforces 100% line, region, and function coverage without project-source exclusions. The project uses [manual platform releases](docs/releasing.md), including an extracted-package smoke on Windows.

The [Intel macOS gate](docs/packaging.md#intel-macos-verification) runs the same checks for x86_64 on an Intel Mac or under Rosetta.

For explicit real-controller verification, see [disposable Jenkins acceptance](docs/live-jenkins.md). It requires a verified local Java/WAR runtime and creates only an owned loopback controller; ordinary tests never launch Jenkins.

Each feature follows OpenSpec explore → propose → proposal commit → apply with failing tests first → implementation commit → review/fixes → review commit → sync/archive → archive commit.
