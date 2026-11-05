# macOS development app

Build on macOS with the pinned Rust toolchain and Apple's `plutil`, `codesign` and `ditto` tools:

```sh
cargo build --locked
cargo run --bin bundle-app --locked -- target/debug/rusty-jenkins-tray "target/bundle/Rusty Jenkins Tray.app"
/usr/bin/ditto -c -k --sequesterRsrc --keepParent "target/bundle/Rusty Jenkins Tray.app" target/bundle/RustyJenkinsTray-macos-dev.zip
```

The command requires an unused `.app` destination. To rebuild, select a new destination or explicitly remove your known build artifact. Existing destinations are preserved even when created during signing; ordinary failures clean the private staging directory. The copied executable retains its permissions. Packaging includes no settings or credentials.

The bundle declares `org.rustyjenkinstray.app`, the product name, the Cargo version's numeric core and macOS 11.0. The latter follows the current binary's deployment target; runtime compatibility on older macOS versions has not been tested. Input validation parses 64-bit arm64/x86_64 Mach-O executable images and their entry points, including images in conventional fat containers. It does not build a universal binary or establish compatibility of arbitrary executables.

Metadata is linted, the staged app is ad-hoc signed, and its signature is verified before exclusive publication. This supports local development identity. Developer ID signing, notarization, trusted distribution, custom app artwork and a Windows installer remain delivery work. GitHub CI is configured to upload a ZIP, preserving executable permissions inside it; a configured job is not a successful remote run.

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
