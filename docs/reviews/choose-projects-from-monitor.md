# Project picker navigation review

Saved controllers with zero monitored jobs now offer **Choose projects** on
the monitor. The card carries the saved controller address and the accessible
button name includes the controller display name. When Settings can accept the
action, it opens the corresponding picker and brings project search into view
and focus. Discovery and durable selection still use the existing picker.

Review found that reopening the already selected controller reset its unsaved
connection fields and project search. The shortcut now reuses that selection
and only requests focus. Switching to a different controller still uses the
existing controller selection and discovery path.

Widget tests exercise two controller contexts, keyboard activation and focus at
640 × 420, unavailable Settings, reopening with an unsaved URL and name, and
returning without changes to the saved settings or polling revision.
