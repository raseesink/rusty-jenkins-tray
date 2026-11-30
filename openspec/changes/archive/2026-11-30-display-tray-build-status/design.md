## Context

The original WinForms code has an unwired, explicitly deactivated click handler that grouped build outcomes and appended names from the last failed build. The native Rust tray already receives effective health from the notification policy, and the monitor already has bounded formatting for the relevant historical metadata.

## Goals / Non-Goals

**Goals:** Provide an explicit native menu entry, clear health grouping and meaningful failure context in a view that works with background and preview sessions.

**Non-Goals:** Additional Jenkins queries, settings changes and build commands.

## Decisions

- Keep the summary in the existing window as a reversible page above the current destination. A scrollable page fits large monitored sets and works independently of each platform's transient notification settings and length limits. Use the existing tray navigation guard and cleanup for accepted work and unsent drafts.
- Reuse the policy's accepted per-job tray statuses and the details formatter for failure history names. Group on health, show activity independently and keep stale rows identifiable. Retain every nonempty group so a single result class and all-healthy sessions also have useful content.
- Use configured controller names and monitored paths, with stable identity ordering. Keep the latest failed build number beside contributor names so users can place them in history.

## Risks / Trade-offs

- Tray summary and icon can report different levels of detail. Reusing the effective policy result keeps acknowledgement and health ordering consistent.
- Rendering the summary can temporarily replace a user's current view. Back preserves the previous destination and the monitor's controls.
