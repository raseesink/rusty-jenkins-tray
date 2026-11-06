## Context

See proposal.md for motivation. Desktop::show renders About/Settings before the monitor and handles collected navigation actions after rendering. Search has an implicit widget ID. Existing build-options and abort/queue confirmations have independent lifetime and keyboard handling. The original MainForm_KeyUp handles F5.

## Goals / Non-Goals

**Goals:** Keep worker refresh/revision logic in Desktop::action and keep keyboard intent separate from side effects until navigation is resolved.

**Non-Goals:** Global OS hotkeys, shortcuts on Settings/About, new job-write shortcuts or configuration changes.

## Decisions

- Collect non-repeated key-down intents only when the monitor owns keyboard admission, using exact logical modifier matching. Consume recognized shortcut events so widgets do not also process them. Leave ordinary editing/navigation keys alone. This avoids using generic key_pressed checks that accept repeats.
- Give monitor search a stable ID and capture its focus before TextEdit processes input. Apply focus/clear after rendering and after navigation decisions. A find intent takes precedence over clear if both occur in a frame; refresh may accompany either.
- Suppress admission while hidden, unfocused, shutting down or a job dialog is already open, then recheck after rendering for newly opened dialogs or navigation. Queue at most one refresh shared with the Refresh button, retaining existing error/revision semantics.
- Add platform-appropriate hints through widget hover text. Keep labels and tab navigation intact; use real keyboard events in widget regressions for each supported modifier representation, modified/repeated events, same-frame navigation and small-window focus.

## Risks / Trade-offs

- egui logical modifier representations differ by platform → verify macOS Command and Windows Control event representations and reject Shift/Alt variants.
- TextEdit or a dialog consumes Escape first → collect only admitted search Escape before rendering and do not touch dialog-owned events.
- Shortcut causes refresh after same-frame navigation → defer intent execution until navigation and dialog state are known.

## Migration Plan

No settings format change. Reverting the implementation restores button-only operation.
