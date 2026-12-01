# Manual release ZIP verification review

On each platform, the release script records the completed ZIP's byte size
and SHA-256 before any GitHub write. The existing post-upload draft query
supplies the attachment name, upload state and fingerprint in one response.
The first platform reports success and leaves the draft unpublished after its
ZIP matches. The second platform publishes after its own ZIP matches, the
exact other-platform ZIP is present and the source recheck passes.
[GitHub REST asset representation](https://docs.github.com/en/rest/releases/assets#list-release-assets) · [GitHub CLI 2.106.0 release export](https://github.com/cli/cli/blob/v2.106.0/pkg/cmd/release/shared/fetch.go#L67-L111)

The original regressions failed in 16 cases across Bash and PowerShell.
Matching attachment names and upload states could obscure missing or invalid
sizes or digests. Both scripts now require an integer byte size and the
expected `sha256:` digest. The review separated failure messages for byte
size and SHA-256 and added an array containing the correct digest and a
same-size local ZIP replacement during upload. A mismatch preserves the
local ZIP and all attachments and stops further release writes.

Verification is point-in-time. It compares this run's ZIP with its own
attachment. Each platform is responsible for verifying its ZIP before the
other platform runs. The operator guide explains how to preserve the failed
draft for inspection and redo the failed upload.

## Validation

The release fixture uses simulated Git and GitHub, a real signed macOS
fixture and PowerShell 7.6.9 on macOS. All 18 fixture tests passed. Bash and
PowerShell syntax, Rust formatting, strict Clippy and strict OpenSpec
validation passed. The arm64 and Intel macOS suites each passed 710
executions, including six native smokes, and covered 100% of 11,672
production lines, 1,240 functions and 17,792 regions.

The Windows package verifier and acceptance contracts passed, and the
Windows GNU/LLVM cross-link built the application and test executables.
Native Windows release execution and live GitHub draft verification remain
open for the first end-to-end release.
