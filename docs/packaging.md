# Development packages

The [signed release metadata contract](updates.md) defines offline authentication of future public release declarations. It does not make the development packages below trusted releases, provide an update endpoint or replace OS publisher signing/notarization.

## macOS app

Build on macOS with the pinned Rust toolchain and Apple's `plutil`, `codesign` and `ditto` tools:

```sh
cargo build --locked
cargo run --bin bundle-app --locked -- target/debug/rusty-jenkins-tray "target/bundle/Rusty Jenkins Tray.app"
/usr/bin/ditto -c -k --sequesterRsrc --keepParent "target/bundle/Rusty Jenkins Tray.app" target/bundle/RustyJenkinsTray-macos-dev.zip
```

The command requires an unused `.app` destination. To rebuild, select a new destination or explicitly remove your known build artifact. Existing destinations are preserved even when created during signing; ordinary failures clean the private staging directory. The copied executable retains its permissions. Packaging includes no settings or credentials.

The bundle declares `org.rustyjenkinstray.app`, the product name, the Cargo version's numeric core and macOS 11.0. The latter follows the current binary's deployment target; runtime compatibility on older macOS versions has not been tested. Input validation parses 64-bit arm64/x86_64 Mach-O executable images and their entry points, including images in conventional fat containers. It does not build a universal binary or establish compatibility of arbitrary executables.

Metadata is linted, the staged app is ad-hoc signed, and its signature is verified before exclusive publication. This supports local development identity. Developer ID signing, notarization, trusted distribution, custom app artwork and a Windows installer remain delivery work. Hosted macOS CI successfully uploaded the development ZIP with the packaged app.

Launch the app normally through Finder or use its executable:

```sh
"target/bundle/Rusty Jenkins Tray.app/Contents/MacOS/rusty-jenkins-tray" --require-bundle
```

`--require-bundle` checks Foundation's runtime bundle identifier before loading configuration. Signature verification is performed by the packager and smoke test, rather than this flag. Ordinary bundled startup uses the same configuration location and native credential identity as `cargo run`.

For fixture-only verification from another working directory, use absolute paths:

```sh
"/absolute/path/Rusty Jenkins Tray.app/Contents/MacOS/rusty-jenkins-tray" --smoke --require-bundle --smoke-output /absolute/path/captures
```

This creates the output directory and exercises native tray animation, hide/reopen, both window captures and cooperative Quit without reading user settings or credentials. The ignored `signed_bundle_has_runtime_identity_and_runs_from_an_unrelated_directory` test also verifies metadata, the published signature, ZIP extraction, the extracted signature and unchanged bundle contents. `scripts/coverage.sh` includes it on macOS. A loose executable intentionally fails `--require-bundle`. The macOS-specific packaging smoke is excluded on Windows; Windows runtime evidence is still outstanding.

Bundle identity is a prerequisite for modern native notifications. This cycle does not implement permission prompts, visible native alerts or sounds; those are the next integration work.

### Intel macOS verification

From the repository root on macOS, add the pinned Intel target and run the
coverage gate. On Apple silicon, the system needs Rosetta to execute the tests.

```sh
rustup target add x86_64-apple-darwin
bash scripts/coverage.sh --intel-macos
```

The gate runs the x86_64 suite, native tray smoke, signed development bundle
and ZIP round trip, and the existing native alert probes. Reports are under
`target/coverage-intel-macos/report/`. The no-argument gate still writes
`target/coverage/`. Both require 100% production line, function and region
coverage.

## Windows x64 portable ZIP

On a Windows development host with Visual Studio C++ build tools and the pinned Rust toolchain, build with static CRT and create a new ZIP:

```powershell
$priorRustFlags = $env:RUSTFLAGS
try {
    $env:RUSTFLAGS = '-C target-feature=+crt-static'
    cargo build --release --bin rusty-jenkins-tray --target x86_64-pc-windows-msvc --locked
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed.' }
} finally { $env:RUSTFLAGS = $priorRustFlags }
cargo run --bin package-windows --locked -- target/x86_64-pc-windows-msvc/release/rusty-jenkins-tray.exe target/package/RustyJenkinsTray-windows-x64-dev.zip
```

Extract the complete ZIP and run `RustyJenkinsTray/rusty-jenkins-tray.exe`. The
unsigned development package requires Windows 10 or later and a graphics adapter
supported by Wgpu. Local release builds use a static C runtime. See the
[manual release procedure](releasing.md).

The archive contains exactly the executable, `manifest.json` and `README.txt` under `RustyJenkinsTray/`. The manifest records the Cargo version, application ID, architecture, fixed executable name and SHA-256 of the archived bytes. It is an integrity record, not proof of publisher trust. The packager validates PE headers/sections, x64 PE32+ architecture, executable/non-DLL characteristics, GUI/CUI subsystem and a file-backed executable entry. It does not prove arbitrary DLL dependency closure or Windows loader acceptance. Identical input bytes generate identical ZIP bytes. The command can run on macOS to package an already-built Windows executable; that does not run Windows code.

The command reads only the input file and never collects adjacent files, settings or vault entries. It stages beside the output and finalizes/synchronizes before publication without replacing existing files, directories or symlinks. Input bytes are read once for validation, hashing and archiving. Use an unused output name; failures return redacted errors and remove private staging.

The default settings path is `%APPDATA%\RustyJenkinsTray\settings.json`.
Credentials are stored in Windows Credential Manager. Closing the window
hides it to the tray. **Open** restores the window and **Quit** ends monitoring.
Deleting the extracted folder removes the application files and leaves settings
and credentials in their per-user locations.

For fixture-only verification on Windows:

```powershell
$metadata = cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json
./scripts/verify-windows-package.ps1 -Executable target/x86_64-pc-windows-msvc/release/rusty-jenkins-tray.exe -Archive target/package/RustyJenkinsTray-windows-x64-dev.zip -Version $metadata.packages[0].version -Captures target/windows-package-smoke
```

Choose a new capture directory. The script checks the exact archive entries, product/version/identity, digest and byte equality; extracts into temporary state; runs the extracted executable from an unrelated directory with a 60-second timeout; and checks the native smoke exit and light/dark captures. It always cleans extraction and stops its process on failure. No real settings, credentials or controllers are accessed by smoke mode. The local Windows release script (`scripts/release-windows.ps1`, see `docs/releasing.md`) builds/packages/verifies and uploads the ZIP to the GitHub Release only after success, retaining captures for diagnosis. Hosted CI, which previously ran this gate, has been retired.

Local macOS tests verify PE fixtures, ZIP round-trip/exact bytes, reproducibility, CLI errors, failed writes/sync/publication and destination races. PowerShell parser and verifier contract tests exercise exact entries/identity/digest/bytes, process failures/timeouts, capture checks and cleanup with a simulated process; run `pwsh -NoProfile -File scripts/test-windows-package-verifier.ps1` on either platform. Hosted Windows CI passed the contract tests, static-CRT release build, extracted executable smoke and ZIP upload at the recorded revision. Signed public Windows delivery and installer verification remain open. See the [hosted evidence](reviews/windows-callback-lifetime-verification.md#hosted-acceptance-complete).
