## Context

The existing release flow already compares a remote version tag with HEAD. The local check asks Git to select one matching tag, which may be a different marker. Both shell commands also need to check the exit status of their source queries.

## Decisions

- Resolve the fully qualified local version tag to a commit, then compare it with the resolved HEAD commit.
- Require a successful porcelain status command with untracked files included.
- Prefer the exact peeled origin tag and fall back to the exact direct ref after a successful empty query. Distinguish a failed query from a missing tag.
- Keep release service mutations behind these checks. Exercise both scripts with disposable fixtures that record every command and release write.

## Verification

Use a real temporary Git repository to demonstrate Git's competing-tag behavior. Exercise dirty, unreadable, missing and mismatched source states through both release entry points.
