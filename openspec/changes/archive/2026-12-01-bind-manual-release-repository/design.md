## Context

Both scripts check an exact version ref with `git ls-remote origin`, then use GitHub CLI to inspect the draft and perform each release transition. Git honors fetch URL rewrites and can use a separate push URL.

## Goals

Use the repository that supplied the tag as the destination for release reads and writes. Preserve the existing source and draft gates.

## Decisions

- Resolve the effective fetch URL with `git remote get-url origin`. Git applies its URL rewrites and chooses the first fetch URL, matching the existing tag query. Keep querying the named remote so Git continues to apply its normal remote configuration.
- Accept GitHub.com HTTPS and SSH clone URLs, including scp-style SSH and GitHub's documented SSH endpoint on port 443. Validate the entire URL before using its owner and repository in an explicit `--repo github.com/OWNER/REPO` argument. Check GitHub CLI authentication against that host.
- Capture the URL once and compare it with the effective URL before and after each network tag check. This keeps the tag queried by the source gate tied to the stored release destination when a configuration change is observed.

## Risks / Trade-offs

- Custom transport endpoints and SSH aliases that do not resolve through Git URL rewriting are rejected with an actionable diagnostic. A GitHub.com clone URL or an alias that Git expands to one works with the documented workflow.
- Source checks take snapshots. The operator keeps Git configuration, checkout and release state stable until both scripts finish.
