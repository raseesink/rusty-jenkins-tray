## Context

The original grid offers an optional URL column. In Rust, both layouts use
the same job-details disclosure, and the project browser action already
validates the saved controller and relative job path.

## Goals / Non-Goals

Make the exact project address easy to inspect and copy when a user expands
details. Keep the job summary compact and reuse existing navigation identity.

## Decisions

- Present the full address as wrapping text and provide an explicit copy
  button. Preserve context paths and the percent encoding of branch names.
- Use the same validated destination as Open project, including when the
  current observation is stale or lacks last-build metadata.
- Dispatch copy through the job command path so existing navigation, hide,
  and quit precedence applies. Use the framework clipboard output already
  used by About.

## Risks / Trade-offs

Long addresses use extra vertical space in the expanded details. Wrapping
keeps actions accessible at the minimum supported window width.
