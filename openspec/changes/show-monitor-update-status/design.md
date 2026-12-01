## Context

Both monitor layouts share a wrapping toolbar. The update service supplies a fixed, redacted state message and admits at most one check. About owns the detailed results and download controls. Monitor navigation already gives Settings, About, Hide, Quit and project-picker entry priority over departing monitor commands.

## Goals / Non-Goals

**Goals**

- Keep status visible and actionable at the supported minimum size in both layouts and themes.
- Keep one source of truth for status and reuse the About result section.

**Non-Goals**

- Changes to publisher trust, scheduling, transfer, installation or tray actions.

## Decisions

- Pair the existing manual button with a status link when the service has an availability, progress or outcome message. Use the existing service message for consistent feedback and use the explicit Check for updates button for workloads. The idle toolbar needs only that button.
- Route both toolbar controls through normal About navigation and position the update heading in view on entry. Ordinary About entry keeps its existing content order. A separate dialog would introduce another path for viewing the same result and managing focus.
- Evaluate toolbar intents after higher-priority page and terminal actions. Opening status details takes priority if both update controls activate in one frame, so reviewing an existing outcome preserves it. Keep accepted checks in the existing worker slot.

## Risks / Trade-offs

- Another toolbar item can cause a second line. Use the existing wrapped layout and test the controls at 640 by 420 points.
- About can remember a scroll position. Explicit update entry targets the heading each time, and then the page returns to normal scrolling.
