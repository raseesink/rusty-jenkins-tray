## Context

Both monitor layouts share a wrapping toolbar. The update service supplies a fixed, redacted state message and admits at most one check. About owns the detailed results and download controls. Monitor navigation already gives Settings, About, Hide, Quit and project-picker entry priority over departing monitor commands.

## Goals / Non-Goals

**Goals**

- Keep status visible and actionable at the supported minimum size in both layouts and themes.
- Keep one source of truth for status and reuse the About result section.

**Non-Goals**

- Changes to publisher trust, scheduling, transfer, installation or tray actions.

## Decisions

- Pair the existing manual button with a short status link based on the same service state as the full message in About. Fixed-length labels preserve room for monitor controls and About provides the verified version and detailed reason. The idle toolbar needs only the manual button.
- Route both toolbar controls through normal About navigation. Put Application updates first for direct entry so Tab reaches its controls after Back. Ordinary About entry retains its original content order and independent scroll position.
- Evaluate toolbar intents after higher-priority page and terminal actions. Opening status details takes priority if both update controls activate in one frame, so reviewing an existing outcome preserves it. Keep accepted checks in the existing worker slot.

## Risks / Trade-offs

- Another toolbar item can consume space needed by job details. Use the existing wrapped layouts and place the theme control in the title strip to retain space beside the update action.
- Scrolling to other sections in About may hide the updates heading. Reset the direct route's scroll state on each entry and keep the ordinary About route's state independent.
