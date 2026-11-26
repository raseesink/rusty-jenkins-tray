# Manual release asset review

Both scripts now require the exact versioned Windows x64 ZIP and one supported macOS ZIP, with each attachment reported as uploaded. They check the draft before and after packaging and inspect it again before publishing. Run the scripts sequentially because the GitHub CLI calls are separate operations.

## Regression evidence

The original scripts failed 23 fixture scenarios, including incorrect extensions on platform ZIPs and extra attachments. The first implementation passed the draft-content tests. Review reproduced two further issues. A successful query with invalid data could look like a missing release, and an incomplete upload could satisfy the name check. The final suite passes seven tests and 45 scenarios through the Bash and PowerShell entry points, including both upload orders, build-time state changes, and the Windows verifier failure path. The Windows script ran under PowerShell 7.6.9 on macOS with a fixture verifier.

GitHub CLI 2.105.0 exposes asset upload state through the release view JSON. See the [GitHub CLI release export](https://github.com/cli/cli/blob/v2.105.0/pkg/cmd/release/shared/fetch.go).

## Native macOS rehearsal

A clean disposable checkout with a local bare origin exercised real Git tag checks. The script refused a dirty tree, untagged HEAD and a version tag missing on origin. After adding the annotated tag to the local bare origin, the script built the release executable, bundled the app and wrote `RustyJenkinsTray-macos-arm64-0.1.0.zip`. Only `gh` was replaced by a fixture during that run. It recorded one draft creation and one upload, leaving the draft with only the macOS ZIP.

The extracted app passed `codesign --verify --strict`. It launched from a separate directory with `--smoke --require-bundle`, exercised the native tray and produced both light and dark window captures. The macOS Rust gate passed formatting, strict Clippy and 100% production coverage across 9,582 lines, 1,012 functions and 14,559 regions.

The project still needs the first GitHub release and the local Windows MSVC build and interactive native smoke for that release. This Mac has no authenticated GitHub CLI session.
