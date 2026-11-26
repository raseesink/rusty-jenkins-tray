## Context

The monitor renders grouped search results in a shared scroll area. Each project already has a stable controller and relative URL identity, and the detailed card owns action admission. The compact view can keep the same loop and action controls.

## Goals

- Shrink the closed project's footprint by lowering card padding and laying out its title, text status, and observed build number together.
- Keep the detailed layout as the startup default and retain the chosen view while the session runs.
- Reuse the existing job action controls when a user expands a compact row.

## Decisions

- The toggle lives next to search. A compact job title is a selectable button. Selecting another project closes the earlier one, and turning Compact view off clears its selection.
- Keep raw status, visible stale errors and active build estimates on the summary row. Keep build-command feedback visible for the affected project even when its controls are closed.
- Use existing identity-based widget scopes for disclosure, including when friendly titles collide. Retain the same search, theme, and dialog behavior.
