## Context

See proposal.md for motivation. Desktop renders JobKey/JobView pairs; keys contain controller identity and a selected relative job URL. Jenkins read helpers already validate HTTP(S) directory URLs, origins and context paths. eframe's links feature is currently disabled because default features are disabled.

## Goals / Non-Goals

**Goals:** Pure, directly testable destination policy and widget-level proof of navigation commands.

**Non-Goals:** Jenkins write actions, browser login management, automatic acknowledgement, or proof that an external browser successfully loaded Jenkins.

## Decisions

- Add desktop::navigation with validated project/console/default destinations. Append only nonempty relative directory references using the URL path setter; reject traversal (including encoded dots), backslashes, queries and fragments before appending. Reuse the Jenkins controller URL validator and append to its path to retain context boundaries. Preserve encoded folder/branch names.
- Construct console URLs from the job directory and numeric last build, ignoring BuildSummary.url. This avoids trusting arbitrary payload destinations and works when Jenkins omits the URL.
- Add explicit accessible buttons and a title label with click sense for the contextual double-click shortcut. Use the raw observed snapshot status, independent of tray acknowledgement.
- Enable eframe links and emit egui OpenUrl commands, using the existing platform integration rather than platform-specific subprocesses. Capture commands in tests without launching browsers.

## Risks / Trade-offs

- [OS browser launch can fail] → eframe delegates and logs failures; document that a navigation request does not verify external browser success.
- [Stale build details] → target the visible observed build number, never an unobserved latest build alias.
- [Nested encoding] → test encoded branch names and controller contexts explicitly.

## Migration Plan

No persisted schema changes. Remove controls/module and links feature to roll back.
