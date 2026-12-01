# Manual release repository binding review

Both manual release scripts derive a GitHub.com repository from the effective
`origin` fetch URL and pass it to every release view, creation, upload and
publication. A disposable Git repository confirmed that URL rewrites and the
first fetch URL agree between `git remote get-url origin` and `git ls-remote`
when a separate push URL is configured.
[Git remote documentation](https://git-scm.com/docs/git-remote)

The Bash and PowerShell fixtures use conflicting `GH_REPO`, `GH_HOST` and
push URL values. They check the explicit repository on every release command,
and check that missing or malformed URLs fail before a release query. Changes
during packaging, an origin tag query or after upload stop further writes and
preserve completed local output, the draft and existing attachments.
GitHub CLI uses `GH_REPO` as a fallback when the repository flag is empty.
[GitHub CLI repository selection](https://github.com/cli/cli/blob/trunk/pkg/cmdutil/repo_override.go)

Review reproduced a PowerShell legacy argument-passing failure. The empty
argument after `--notes` disappeared, leaving `--repo` immediately after
`--notes`. Both release commands now send an explicit `--notes=` argument.
Review also exercised empty, dot and dot-dot repository names after removing
the clone suffix, and checked that a malformed URL's embedded credential
does not appear in the diagnostic.

## Validation

The original scripts failed 54 subtests for the new regression cases.
The initial implementation passed all 21 fixture tests. Review confirmed
that draft creation in legacy mode, malformed URL rejection and the normal
publication paths pass after the fix. Bash and PowerShell syntax checks,
ShellCheck, Rust formatting, strict Clippy and the portable Windows package
verifier and acceptance runner contracts passed.

The immediately preceding arm64 and Intel macOS Rust suites each passed
710 executions, including six native smokes, with 100% of 11,672 production
lines, 1,240 functions and 17,792 regions covered. This cycle reused those
reports for the unchanged Rust sources, tests, lockfile and toolchain. Live
GitHub publication and interactive Windows acceptance remain pending.
