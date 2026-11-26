## Why

The private repository runs the full `Rust quality` matrix (macOS at a 10x
minute multiplier plus Windows) on every push and pull request, at 35-55
minutes per run, and has triggered GitHub Actions minute alerts. Releases are
occasional and made by hand, and both target platforms are available locally
(a Mac and a Windows machine), so hosted runners are not needed.

## What Changes

- **BREAKING (process)**: Remove `.github/workflows/ci.yml`. Nothing runs on
  push or pull request any more; formatting, Clippy, tests and coverage stay
  local responsibilities.
- Keep `.github/workflows/live-jenkins.yml` unchanged. It is already
  `workflow_dispatch` only and costs nothing unless dispatched by hand. It is
  not part of the release procedure.
- Add a local, manual, two-machine release procedure that publishes a GitHub
  Release for hand download:
  - macOS script: build release, bundle and zip the `.app`, create a **draft**
    GitHub Release for the version tag and attach the macOS zip.
  - Windows script: build the static-CRT x64 MSVC release, package it, run the
    existing extracted-package verification and smoke, attach the Windows zip
    to the same draft, then publish it.
  - Both scripts refuse dirty trees and require `HEAD` to be the `v<version>`
    tag that matches the Cargo package version.
  - No unit tests, Clippy or coverage are run by the release scripts.
- Move the Windows "verify before upload" gate from hosted CI to the local
  Windows release script.
- Document the procedure in `docs/releasing.md`.

Non-goals: signed update manifests or in-app update delivery for these
releases (download-by-hand only), code signing/notarization, installers, and
any hosted build. The in-flight `hosted-windows-toast-probe` change assumes a
hosted Windows workflow; it is superseded by this direction and should be
revisited or dropped separately.

## Capabilities

### New Capabilities
- `manual-release`: local, manually invoked, two-machine procedure that
  builds both platform downloads from one tagged commit and publishes them as
  a single GitHub Release without using hosted runners.

### Modified Capabilities
- `windows-portable-package`: the "Gate Windows artifact upload on extracted
  smoke" requirement moves from configured Windows CI to the local Windows
  release procedure, gating the release upload instead of a CI artifact upload.

## Impact

- `.github/workflows/ci.yml` deleted; development `-dev` CI artifacts stop.
- New `scripts/release-macos.sh` and `scripts/release-windows.ps1`, reusing
  `bundle-app`, `package-windows` and `scripts/verify-windows-package.ps1`.
- Requires the `gh` CLI, authenticated with release write access, on both
  machines, plus the existing Rust toolchain and the MSVC build tools on Windows.
- Docs that describe hosted CI evidence (`docs/validation.md`,
  `docs/reviews/windows-portable-package.md`) get a short note that CI is
  retired; historical evidence stays as written.
- GitHub Actions minutes: zero for normal development and releases.
