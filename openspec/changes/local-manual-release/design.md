## Context

`ci.yml` currently does everything on every push: quality gate, coverage, the
macOS dev bundle and the Windows package plus extracted smoke. The packaging
pieces are already standalone and runnable locally:

- `cargo run --bin bundle-app -- <exe> <app>` (ad-hoc signs, refuses to overwrite)
- `/usr/bin/ditto -c -k --sequesterRsrc --keepParent <app> <zip>`
- `cargo run --bin package-windows -- <exe> <zip>` (deterministic, refuses to overwrite)
- `scripts/verify-windows-package.ps1 -Executable -Archive -Version -Captures`
  (needs a new captures directory and an interactive desktop for the smoke)

The developer has a Mac (arm64) and a Windows machine, both with a checkout and
the Rust toolchain. `gh` 2.105 is available on the Mac. No GitHub Releases or
tags exist yet; Cargo version is `0.1.0`.

## Goals / Non-Goals

**Goals:**
- Two thin scripts that only orchestrate existing commands plus `gh`.
- Either machine can go first; the second one publishes.
- Fail before any upload when preconditions or verification fail.

**Non-Goals:**
- Automating the tag push, release notes generation, or version bumping.
- Universal (arm64 + x86_64) macOS binaries.
- Signed update manifests, notarization, Authenticode.
- Running any test suite during release (the developer runs the local quality
  gate separately when they choose).

## Decisions

1. **Local scripts + `gh` instead of a dispatch-only workflow.** Zero Actions
   minutes, and the Windows smoke runs on real hardware. Alternative
   (manual hosted Windows build) costs ~20 billed minutes per release and was
   rejected by the developer.

2. **Tag is created and pushed by hand before running scripts.**
   `git tag v0.1.0 && git push origin v0.1.0`. Scripts only verify it:
   `git describe --exact-match --tags HEAD` equals `v<cargo version>`,
   `git ls-remote --tags origin v<version>` resolves to the same commit, and
   `git status --porcelain` is empty. Cargo version is read via
   `cargo metadata --no-deps --format-version 1 --locked`. Keeping tag creation
   manual avoids scripts that push to the remote implicitly.

3. **Symmetric draft handling.** Both scripts run the same sequence:
   ```
   check preconditions
   gh release view <tag> --json isDraft,assets
     missing   -> (create later)
     published -> fail
     has my asset -> fail
   build + package (+ Windows verify)      <- no network writes yet
   gh release create <tag> --draft --verify-tag --title <tag> --notes ""   (if missing)
   gh release upload <tag> <zip>            (no --clobber)
   gh release view <tag> --json assets
     both platform zips present -> gh release edit <tag> --draft=false
   ```
   The state check happens before building so a published release is never
   rebuilt for. Platform assets are recognised by the prefixes
   `RustyJenkinsTray-macos-` and `RustyJenkinsTray-windows-x64-`.
   Alternative: macOS always creates, Windows always publishes. Rejected because
   it forces an order across two machines for no benefit.

4. **Build outputs go under `target/release-out/<version>/`.** Fresh per
   version; the scripts refuse to run if the zip already exists locally, which
   matches the no-overwrite behaviour of `bundle-app` and `package-windows`.
   Windows smoke captures go to `target/release-out/<version>/windows-smoke`.

5. **Windows static CRT via environment.** The script sets
   `RUSTFLAGS=-C target-feature=+crt-static` for the
   `cargo build --release --bin rusty-jenkins-tray --target x86_64-pc-windows-msvc --locked`
   step only, exactly as `ci.yml` did, and clears it before running
   `package-windows` so the packager is not rebuilt with different flags
   (cargo would otherwise rebuild everything).

6. **macOS zip names include the architecture** from `uname -m`
   (`arm64` -> `RustyJenkinsTray-macos-arm64-<version>.zip`), so a later
   Intel build would not collide.

7. **Keep `live-jenkins.yml`.** It is already manual-only, costs nothing unless
   dispatched, and the `live-jenkins-acceptance` spec refers to "manual CI".
   Removing it would require a further spec change outside this scope.

## Risks / Trade-offs

- [Release builds are never exercised by any automated test gate] -> The
  developer runs the local quality gate before tagging when they want it;
  `docs/releasing.md` lists the recommended commands as an optional checklist.
- [Both machines must be on the exact tag commit] -> Enforced by the tag/HEAD
  and remote tag checks.
- [Interrupted run leaves a draft with one asset] -> Harmless: the draft is
  invisible to the public; rerunning the other platform completes it. A bad
  asset can be removed by hand with `gh release delete-asset`.
- [Windows smoke needs an interactive desktop session] -> Documented; the
  script must be run from a logged-in session, not over a headless SSH shell.
- [No more hosted regression signal on push] -> Accepted cost-saving decision.

## Migration Plan

1. Delete `ci.yml` and push; confirm in the Actions tab that pushes no longer
   start runs.
2. Optionally cancel any in-progress `Rust quality` runs:
   `gh run list --workflow ci.yml --status in_progress`.
3. First release: tag `v0.1.0`, run both scripts, confirm one published release
   with two zips.

Rollback: restore `ci.yml` from git history.
