## Context

The original app exposed the option in notification settings. Its transition grouping treated unstable and failed results as errors, and configuration stored the checkbox value. The Rust app already stores raw completed observations and filters activity by event kind.

## Decisions

- Persist one default-off boolean with the current notification preferences. Old files retain the existing separate categories.
- Classify both sides of a transition under the current setting at event creation. Keep raw completed observations and event payload results for use by later transitions, tray health and displays.
- Use the existing settings transaction and preference-only update path. Reuse the selected event kind for filters and alerts.
- Carry the original value through both import decoders, preview and opt-in preference replacement. Copy only the imported classification bit, preserving the current recording and muted choices.

## Verification

Test both transition directions, repeated observations, toggling and muted events. Exercise settings persistence, keyboard activation, failed saves and both migration formats.
