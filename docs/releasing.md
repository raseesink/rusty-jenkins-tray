# Releasing

Releases are made by hand from two local machines (a Mac and a Windows
machine) and published as one GitHub Release for manual download. No GitHub
Actions run on push, pull request or release, so normal development uses no
Actions minutes. The only remaining workflow, `Disposable Jenkins acceptance`,
runs only when dispatched by hand and is not part of releasing.

These releases carry no signed update manifest and are not offered by the
in-app updater. Builds are ad-hoc signed (macOS) or unsigned (Windows)
development packages.

## Prerequisites (both machines)

- A clean checkout of this repository with the Rust toolchain.
- An `origin` fetch URL for the GitHub.com repository that will host the release.
  The scripts support `https://github.com/OWNER/REPO.git`,
  `git@github.com:OWNER/REPO.git`, `ssh://git@github.com/OWNER/REPO.git` and
  GitHub's `ssh://git@ssh.github.com:443/OWNER/REPO.git` form, with optional
  `.git` suffixes. Git's fetch URL rewrites apply. Check the effective URL with
  `git remote get-url origin`.
- The GitHub CLI, authenticated with write access to releases via
  `gh auth login --hostname github.com`.
  Use a version that includes asset `size` and `digest` in
  `gh release view --json assets`, such as 2.106.0.
- macOS: Python 3 on PATH. Windows: PowerShell 7 (`pwsh`).
- Windows: the MSVC build tools and the `x86_64-pc-windows-msvc` target, and
  an interactive desktop session (the package smoke opens a window and tray
  icon; a headless SSH shell will not work).

## Optional local quality gate

The release scripts run no formatting, Clippy, tests or coverage. When you
want that assurance, run it yourself before tagging:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
bash scripts/coverage.sh
```

## Local Windows acceptance

From a signed-in Windows desktop with graphics, audio, PowerShell 7 and
the x64 MSVC toolchain available, run the gate against a clean commit.
Install `cargo-llvm-cov` if it is missing. Use a fresh run name each time.

```powershell
pwsh -NoProfile -File scripts/accept-windows.ps1 -RunName before-release
```

The command runs formatting, strict Clippy, the instrumented test suite,
and the native window/tray, disposable credential and silent WAV fixtures.
The Windows desktop smoke also launches a disposable bad-settings instance
through the Windows shell, checks its native startup error and dismisses
the dialog owned by that instance.
It then checks 100% production line, function and region coverage and
builds a static-CRT portable development ZIP for an extracted native smoke.
The evidence stays under `target/windows-acceptance/<run-name>/`. Check
`result.json` for the commit, completed stages and outcome, and the adjacent
logs, coverage reports and package capture files for details. A failed run
keeps the evidence it produced and a fresh run name keeps it available.

To record manual toast activation with the same evidence, run from a Windows
desktop that permits notifications and stay at the terminal for the final
probe.

```powershell
pwsh -NoProfile -File scripts/accept-windows.ps1 -RunName before-release-with-toast -InteractiveToast
```

After packaging, click the body of each of the three fixture notifications
as prompted. The runner saves their results to `interactive-toast.log` and
sets `toast_probe_requested` in `result.json`. A failed manual probe preserves
the automated results and package. The runner checks the source before and
after the probe. See the [toast probe instructions](notifications.md#interactive-windows-toast-check).

The acceptance gate leaves GitHub releases untouched. Jenkins controller
acceptance and publisher signature checks have separate procedures.

## Steps

1. Set `version` in `Cargo.toml`, commit, then tag and push the tag:

   ```bash
   git tag v0.1.0
   git push origin v0.1.0
   ```

   If `origin` has a separate push URL, make sure the tag is also present in
   the fetch repository. Both scripts check the tag there and pass that
   repository explicitly to every GitHub release command.

2. On each machine, check out the tag and run its script. Either machine may
   go first:

   ```bash
   git fetch --tags && git checkout v0.1.0
   bash scripts/release-macos.sh
   ```

   ```powershell
   git fetch --tags; git checkout v0.1.0
   pwsh -NoProfile -File scripts/release-windows.ps1
   ```

   Wait for the first script to finish before starting the second. The
   first creates a **draft** release and attaches its ZIP. Each script checks
   the GitHub-reported byte size and SHA-256 of its own attachment against the
   local ZIP fingerprint recorded after packaging. The second publishes once
   its fingerprint matches and GitHub reports both exact versioned ZIPs as
   uploaded.

3. Use the owner and repository from the origin fetch URL in place of
   `OWNER/REPO`. Confirm that
   `gh release view v0.1.0 --repo github.com/OWNER/REPO --json isDraft,assets`
   shows a published release with `RustyJenkinsTray-macos-<arch>-<version>.zip`
   and `RustyJenkinsTray-windows-x64-<version>.zip`.

Outputs are written under `target/release-out/<version>/`; Windows smoke
captures are kept in `target/release-out/<version>/windows-smoke` for
diagnosis.

## What the scripts refuse

Each script exits with a readable reason, before building and without changing
any release, when:

- the working tree is not clean;
- the effective `origin` fetch URL is missing or is not a supported
  GitHub.com clone URL;
- `HEAD` is not exactly tag `v<Cargo version>`, or that tag is missing on
  `origin` or points at a different commit there;
- the release for the tag is already published;
- its own platform zip is already attached to the draft;
- the draft contains an extra attachment, an incomplete upload, or a ZIP
  for a different version or architecture;
- local output for that version already exists in `target/release-out/`.

Other tags on the release commit are allowed. Both scripts require successful
Git checks for the clean tree and exact version ref on `origin` before building.

Before creating a draft, uploading a ZIP or publishing, the script checks
again that the worktree is clean, the origin fetch URL is unchanged, and HEAD
and both exact version tags still point to the original commit. A failed check
stops further writes and leaves any local ZIP, draft or uploaded asset in
place for inspection. These are point-in-time checks. Keep the checkout, tag
and origin configuration stable until both platform scripts finish.

Before any release write, the macOS script extracts its ZIP to a temporary
directory and verifies the restored app's signature, bundle identity, version
and executable permissions. It checks that the ZIP fingerprint stays stable
during verification and clears the temporary extraction. A failure leaves the
local output and any draft attachments in place.

The Windows script fails before uploading if the extracted package fails its
byte/digest checks or the native smoke. See [Packaging](packaging.md).

The upload check uses a single draft snapshot. Keep the draft and attachments
stable until both scripts finish. A missing, invalid or mismatched fingerprint
stops the script and leaves the local ZIP and draft attachments for inspection.

On macOS, run `python3 scripts/test-manual-release.py` with PowerShell 7 on
PATH to exercise both release scripts against local fixtures. The fixture
suite uses the real macOS signature and ZIP tools. Native Windows extraction
and smoke run on the Windows machine during a release.

## Recovering from a partial release

Run the other platform's script after the first script reports a verified
attachment. If upload or verification failed, inspect the draft before
proceeding. Check the CLI version and compare the reported asset size and
digest with the local ZIP. To redo the failed platform, remove its draft
attachment if present and its local output, then rerun that platform's script.
The following commands redo the macOS example above. Replace `OWNER/REPO`
with the owner and repository from the origin fetch URL.

```bash
gh release delete-asset v0.1.0 RustyJenkinsTray-macos-arm64-0.1.0.zip --repo github.com/OWNER/REPO
rm -rf target/release-out/0.1.0
```

To roll back the whole change of process, restore `.github/workflows/ci.yml`
from git history.
