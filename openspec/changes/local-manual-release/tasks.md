## 1. Stop hosted runs

- [x] 1.1 Delete `.github/workflows/ci.yml`; verify `grep -lE '^\s*(push|pull_request|schedule):' .github/workflows/*.yml` finds nothing and `live-jenkins.yml` still only declares `workflow_dispatch`
- [ ] 1.2 After pushing, confirm with `gh run list -L 3` that the push started no new run

## 2. macOS release script

- [ ] 2.1 Add `scripts/release-macos.sh` precondition checks (clean tree, `HEAD` exactly at `v<cargo version>`, tag present on origin at the same commit, release not published, macOS asset not already attached); verify each refusal by running it on an untagged commit and a dirty tree and observing a non-zero exit with a readable reason and no release created
- [x] 2.2 Add build/bundle/zip steps writing `target/release-out/<version>/RustyJenkinsTray-macos-<arch>-<version>.zip` with no fmt/clippy/test/coverage; verify the zip unpacks to a `.app` that passes `codesign --verify` and launches
- [x] 2.3 Add draft-create, upload (no clobber) and publish-when-both-present steps per design decision 3; verify by `bash -n` and a dry review of the `gh` command sequence

## 3. Windows release script

- [ ] 3.1 Add `scripts/release-windows.ps1` with the same precondition checks as 2.1; verify refusals on the Windows machine the same way
- [ ] 3.2 Add static-CRT MSVC release build, `package-windows` and `verify-windows-package.ps1` gate writing `target/release-out/<version>/RustyJenkinsTray-windows-x64-<version>.zip` and `windows-smoke` captures; verify that a forced verifier failure (e.g. a pre-existing captures directory) exits non-zero before any `gh` write
- [x] 3.3 Add the shared draft/upload/publish logic; verify the script parses with `pwsh -NoProfile -Command "[ScriptBlock]::Create((Get-Content -Raw scripts/release-windows.ps1)) | Out-Null"`

## 4. Documentation

- [x] 4.1 Write `docs/releasing.md` (tag/push, run either script first, then the other; interactive desktop needed for Windows smoke; optional local quality-gate checklist; cleanup with `gh release delete-asset`); verify it covers every step in design.md Migration Plan
- [x] 4.2 Add a short note to `docs/validation.md` and `docs/reviews/windows-portable-package.md` that hosted CI is retired and the Windows gate now runs in the local release procedure; verify historical evidence text is unchanged
- [x] 4.3 Retire the superseded `hosted-windows-toast-probe` change (it assumed a hosted Windows workflow); verify `openspec list` no longer shows it

## 5. First release end to end

- [ ] 5.1 Tag and push `v0.1.0`, run the macOS script then the Windows script; verify `gh release view v0.1.0 --json isDraft,assets` shows a published release with exactly the two platform zips and `gh run list -L 3` shows no new Actions run
- [x] 5.2 Run `openspec validate local-manual-release --strict` and verify it passes

The [local release review](../../../docs/reviews/exact-manual-release-assets.md) records the real macOS release ZIP, refusal checks, PowerShell fixture results and the remaining native Windows and GitHub acceptance.
