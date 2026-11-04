## Context

The read client already validates URL origin/context, bounds each response, and retains optional job class. The original JenkinsService treats color-less entries as containers. Discovery must fit the server/project settings flow and distinguish same-name jobs in different folders.

## Goals / Non-Goals

**Goals:** Complete, deterministic leaf discovery through the existing transport, with preserved ancestry and explicit bounds/failures.

**Non-Goals:** No selection persistence, concurrent crawling, UI progress, polling, or job mutations here.

## Decisions

- Add optional color to JobEntry and request it in the child tree. Recognize the exact standard folder/multibranch/organization class names, then fall back to absent color. Using only a class allowlist would omit custom plugin containers that the original could handle.
- Use a heap stack and push child entries in reverse order for depth-first server order without recursive function calls. Keep name components separately from URLs; joining names into URL paths would corrupt encoded branch names.
- Share read-client resource validation with discovery, including leaf destinations. Normalize trailing slashes, origin/default ports and URL dot segments using the existing URL parser. Preserve existing percent escapes; do not claim to resolve all server-side URL aliases.
- Track normalized resource URLs with a visited set seeded by the controller. First depth-first encounter wins. Count controller, containers and leaves against one explicit caller budget; duplicates are free. Keep the existing four-MiB response cap and per-request deadlines.
- Return either a complete Vec of DiscoveredJob (path components and JobEntry) or a closed DiscoveryError (Read or LimitExceeded). A partial-success report would require settings/polling policy not yet implemented, so this boundary must not silently present incomplete results.
- Exercise real recursive HTTP request sequences through loopback fixtures, not a second fake traversal implementation. Test nesting, classes/fallback, ordering, encoded branches, cycles/duplicates, exact limits, unsafe URLs and initial/nested failures.

## Risks / Trade-offs

- [Unknown leaf plugins can omit color] → Preserve original semantics; incompatible child-list responses fail explicitly instead of inventing health/selection.
- [Discovery can be long with many folders] → Explicit resource budget and existing request timeout bound work; cancellation/progress belong to worker integration.
- [A server may advertise a public URL different from the configured endpoint] → Fail existing origin/context validation; do not forward credentials implicitly. Any future alias/rewrite feature needs an explicit configuration contract.
