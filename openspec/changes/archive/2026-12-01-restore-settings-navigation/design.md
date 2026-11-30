## Context

The Rust Settings renderer owns controller and preference widgets. The desktop shell supplies alert and login controls, owns page navigation, and applies durable settings effects after rendering. Import can replace Settings and lock ordinary page navigation while an accepted commit is active or unresolved.

## Goals / Non-Goals

Keep settings ownership and side effects where they are today. Use the existing desktop palette and native window, with the three categories readable at the supported minimum size. Preserve the existing persistence and worker protocols.

## Decisions

- Use a horizontal row of labelled selectable buttons above the content scroll area. This retains the original tab organization while reserving the window width for the controller editor and project search. Each category has its own scroll identity so changing categories cannot inherit an unrelated scroll offset.
- Keep the selected category in session state. Ordinary Settings entry keeps this selection. Monitor project routes explicitly select Servers and projects in the existing picker admission path.
- Keep import access in the fixed Settings controls. Once opened, the dedicated import view has priority over all categories, and existing accepted or unresolved import guards continue to own navigation. Moving import under a single category would make its former global entry harder to find.
- Use the existing credential, server-removal and login dismissal methods as part of category transitions. Accepted worker requests retain their ownership and continue to be polled by the desktop.

## Risks / Trade-offs

- The selector consumes vertical space. Verify real widget bounds and project-search focus at 640 by 420 points.
- Auxiliary controls live in the shell. Keep alert and login operations in the scroll body alongside their category and within the same import visibility guard.
