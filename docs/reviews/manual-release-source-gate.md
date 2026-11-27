# Manual release source verification

Both platform scripts now verify a clean worktree and resolve the exact
Cargo version tag locally and on origin. A separate marker on the same
commit no longer affects eligibility. A failed Git command now stops
packaging with a readable error.

The first fixture tests reproduced both failures in Bash and PowerShell.
Review also found that a successful origin query with an incomplete line or
with the wrong ref could pass a commit-only comparison. The scripts now
compare the complete expected response. The regression suite checks dirty
or unreadable status, missing and mismatched tags, both origin query failures,
and lightweight and annotated tag lookup.

Both scripts ran against real Git in temporary checkouts with a local bare
origin. They refused an untagged commit, a tag missing from origin and a
dirty tree even with untracked files hidden in Git configuration. Both
accepted the correct version ref with a competing tag for lightweight and
annotated versions, then stopped at the simulated published-release check.
All release calls used fixtures on macOS. Native Windows release acceptance
and the first GitHub release remain open.

The complete 11-test release fixture suite passed. Rust production and test
sources are identical to the revision that passed the latest 100% coverage
gate.
