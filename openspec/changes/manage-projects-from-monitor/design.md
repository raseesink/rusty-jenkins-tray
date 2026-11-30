## Context

`Desktop::show` renders a controller heading before its jobs in both layouts. Empty controllers already post a picker request to the same frame's navigation handler.

## Goals / Non-Goals

The populated group heading gives keyboard and pointer users the same route to Settings. Group disclosure and the monitor's job filters keep their current behavior.

## Decisions

Place Manage projects in the controller header row before rendering any jobs. Use the exact saved controller URL for request identity and expose the display name and address through accessibility metadata. Reuse the existing availability check and navigation so drafts, discovery revisions and durable saves follow the same rules.

## Risks / Trade-offs

The extra button competes with long names at minimum width. Allow the heading row to wrap and use the compact spacing already applied to disclosure. Exercise compact layout, collapsed groups and keyboard activation in widget tests.
