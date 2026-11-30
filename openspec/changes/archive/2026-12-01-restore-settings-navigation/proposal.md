## Why

The original Jenkins Tray groups settings under Servers and projects, Notifications, and General. Rusty Jenkins Tray currently puts all of these controls in one long list, so finding an unrelated preference means scrolling past controller and project controls.

## What Changes

- Add a fixed, keyboard-operable selector for the three Settings categories, with a visible selection and independent scrolling content.
- Keep the original-settings import entry visible across categories and preserve the import workflow's navigation precedence.
- Route Monitor project actions straight to Servers and projects and focus search for the requested saved controller.

## Capabilities

### New Capabilities

### Modified Capabilities

- `desktop-tray-shell` adds Settings category selection, session navigation, and category exit handling.
- `desktop-project-selection` explicitly routes both monitor actions into Servers and projects regardless of the previous category.

## Impact

Affects the shared macOS and Windows Settings rendering and navigation tests. The change uses the current settings store and background services.
