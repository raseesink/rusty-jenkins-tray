# Manual release source recheck review

Both entry points capture the clean checkout's HEAD before reading Cargo
metadata. They revalidate the worktree, HEAD and exact local and origin
version tags before building, creating a draft, uploading or publishing.
A failure preserves completed local packaging, any empty draft and any
attachments already uploaded. Git and GitHub state are observed separately
at a point in time.

The initial regressions produced 24 failures across Bash and PowerShell.
They cover tracked and untracked changes, failed Git status and ref queries,
an unchanged HEAD with a moved tag, and HEAD and both tags moving together.
They also check that the completed ZIP survives each refusal, an empty
draft survives a failed check before upload, and both attachments survive
a failed check before publication.

Review reproduced one more failure on both entry points. An edit during
the origin query reached upload because the local checks had already
finished. The scripts now reread local state after the origin query. The
regression exercises the second source check after draft creation and
verifies that the draft stays empty.

Review also restored the authentication check before the first origin
query. The fixture verifies that unauthenticated runs report that failure
before querying origin.

The fixture suite runs both release scripts with simulated Git and GitHub
commands, an ad-hoc-signed macOS fixture and PowerShell 7.6.9 on macOS.
The portable Windows package verifier and acceptance runner contracts
passed. The first live GitHub release and interactive Windows acceptance
remain separate platform checks.

## Validation

All 16 dual-platform fixture tests passed. Bash and PowerShell syntax
checks, Rust formatting, strict Clippy and strict OpenSpec validation
passed. The arm64 and Intel macOS suites each passed 710 executions,
including six native smokes, with 100% of 11,672 production lines,
1,240 functions and 17,792 regions covered.
