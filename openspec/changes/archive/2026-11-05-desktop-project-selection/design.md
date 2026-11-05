## Context

The existing recursive client discovers folder/multibranch leaves with validated URLs, bounded reads and a resource budget. ConfigStore persists selection batches atomically. ControllerSettings owns the sole store and Desktop publishes successful changes to its polling revision. See proposal.md for motivation.

## Goals / Non-Goals

Integrate these boundaries into the actual Settings UI. Keep HTTP/vault operations off the event thread, maintain saved choices across incomplete discovery, and make discovery lifetime part of desktop shutdown. Credential editing, native notifications, legacy import and packaging are subsequent features.

## Decisions

- Extend JenkinsClient with discover_until(max_resources, cancellation predicate); discover remains a compatibility wrapper. Check before root, on each iterative traversal step and before returning. A cancelled result is incomplete, never a truncated successful list.
- Add an actor-like DiscoveryWorker with request/result channels, generation-based cancellation and one thread. Coalesce queued requests, suppress obsolete publication, expose nonblocking stop/is_finished and explicit join. Test source injection and gated threads establish ordering, cancellation, panic and receiver closure behavior.
- JenkinsDiscovery uses the existing vault client with a ten-second read deadline and 10,000-resource budget. Share the vault provider via its Arc-backed clone; this does not copy/relocate controller secrets. Construction stays separate from worker credential reads.
- ControllerSettings owns the optional discovery worker, current revision/controller, loaded jobs, loading/error state and search. Desktop ticks discovery even while Settings/window is hidden. Selecting/saving a server starts discovery; changing server identity invalidates the previous list. Draft URL text does not change the saved discovery identity until Save.
- Render a project panel below the server editor. Merge discovered jobs with saved-but-absent selections, key widgets by URL, show full names and an unavailable marker, and search case-insensitively. Individual, visible-batch and clear-all commands use ConfigStore before returning a durable change to Desktop. Reuse the existing monitoring reconciliation.
- Quit requests stop on both workers and waits without blocking the event loop until both finish; only then join. Drop remains a final cleanup path. Tests without an attached discovery worker never perform network/keychain reads; production startup attaches it explicitly and native smoke stays fixture-only.

## Risks / Trade-offs

- Cancellation cannot interrupt a currently executing HTTP or OS vault call; bounded HTTP and between-read checks limit traversal shutdown delay, while OS authorization follows native behavior.
- Saved missing jobs remain monitored deliberately; users can uncheck them or clear the controller's choices.
- Project persistence remains a small synchronous local file operation, matching controller edits. Worker generations prevent network completion from overwriting a newer view.
- macOS runtime/screenshot evidence does not establish Windows execution. Preserve CI checks and explicit platform limits.

## Migration Plan

No configuration schema change. Existing selections populate the picker immediately as saved choices; discovering a controller never replaces them. Existing explicit/default settings paths remain unchanged.
