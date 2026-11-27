## Context

Compact titles use buttons for disclosure and detailed titles use clickable labels. Both layouts already compute a validated contextual destination per job.

## Goals / Non-Goals

Use the same browser dispatch for both titles and preserve immediate disclosure and keyboard activation.

## Decisions

Keep the title response in both branches and handle the double-click once after the layout-specific rendering. In compact view the first click changes disclosure immediately. A recognized double-click takes precedence over a second disclosure toggle. This keeps the ordinary button response immediate, which delaying a single click until the double-click interval expires would sacrifice.

## Risks / Trade-offs

Expanding a row changes content below its title. Test real successive pointer clicks, including the closed and open starting states, to verify the same title receives the second click.

## Migration Plan

No settings or persisted state changes are required.
