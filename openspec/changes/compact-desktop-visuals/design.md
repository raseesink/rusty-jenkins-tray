## Context

See proposal.md. Desktop::show selects stock egui themes and a 12-point item gap; job frames inherit the page fill. The native smoke fixture already captures actual light/dark windows. Shared settings/about pages use the same egui context.

## Goals / Non-Goals

**Goals:** Centralize presentation values and apply them before panel construction; improve density and hierarchy without altering action admission or routing.

**Non-Goals:** New navigation, icon fonts, theme persistence, service changes or tray palette changes.

## Decisions

- Add a small internal presentation module applying both theme styles through the egui context. Warm stone light page, lighter cards, dark slate counterparts, teal selection/primary actions and visible focus/hover strokes replace stock neutral widgets. Use existing egui buttons so accesskit labels and keyboard semantics survive; avoid custom clickable painted rectangles.
- Compact title typography and remove the subtitle row. Keep a wrapping toolbar and search label so narrow windows retain actions. Give Refresh explicit primary fill/text and other actions consistent padding, rounding and borders.
- Use theme-dependent error/success/warning text colors with readable contrast. Preserve result meanings and all status strings; use the theme's weaker text color for secondary addresses.
- Verify behavior through existing real-widget regressions plus a targeted compact-header/theme-switch/keyboard regression. Inspect real native screenshot captures rather than treating palette assertions as visual proof.

## Risks / Trade-offs

- Larger button padding may wrap sooner → retain wrapping toolbars and exercise a narrow viewport.
- Style updates can lag a frame → configure both theme styles before selecting the theme; verify toggling and native captures.
- Platform font/rendering differences → record macOS evidence and retain Windows runtime as an explicit outstanding verification.

## Migration Plan

No data migration. Revert presentation changes to roll back.
