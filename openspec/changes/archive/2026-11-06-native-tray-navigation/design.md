## Context

See proposal.md. Desktop::action owns tray/window lifecycle, but page buttons currently set flags directly. About preserves settings_open as its return page. dismiss_transient already clears unsent dialogs and sensitive drafts without stopping accepted workers. ImportUi::committing remains true for uncertain outcomes, and cancellation deliberately does not abandon accepted commits. NativeTray creates a fixed menu and maps native IDs to Action.

## Goals / Non-Goals

**Goals:** One page-navigation boundary shared by tray and buttons, with existing page return semantics and session ownership.

**Non-Goals:** New windows, notification activation/relaunch, changes to credential mutation payloads or import commit protocol.

## Decisions

- Add Settings/About actions and a shared guarded navigation helper. Navigation first reveals/focuses the existing window, then either selects the destination with normal transient cleanup, or retains Settings for committing imports. An unavailable Settings event reveals the current page only; its menu entry is disabled at construction using settings-store availability.
- Preserve non-secret controller name/URL drafts, existing search/report/activity/acknowledgement and accepted workers. About retains its underlying page. Do not call settings_changed or refresh merely for page navigation.
- Route page buttons through the same boundary. Return from the monitor render path before executing collected new job actions when a page destination wins, matching existing About behavior and extending it to Settings. Explicit same-frame Quit/Hide requests still execute. Acknowledgement actions inside rendering also respect the page boundary.
- Keep native menu definitions in a small pure list used by construction and tests, and map stable menu IDs to the two actions. Existing native smoke exercises actual menu creation; widget/action tests cover routed destinations, while isolated native fixture captures verify the resulting pages. Do not claim physical menu selection or Windows execution from those tests.

## Risks / Trade-offs

- Hiding accepted/uncertain import effects behind About → prioritize Settings whenever committing is true, preserving the import UI.
- Cleanup accidentally drops accepted work → retain worker ownership and test pending build/credential/import completion explicitly.
- Two page paths drift → reuse one helper for tray and buttons and test origin/Back and no-refresh invariants.

## Migration Plan

No stored-format change. Reverting removes the two menu entries and restores prior page-button routing.
