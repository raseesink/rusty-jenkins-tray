## Why

The user finds the current fonts hard to read. The app uses stock Ubuntu Light with 13-point body/button text, and egui's strong treatment changes color rather than weight. Improve readability consistently on macOS and Windows.

## What Changes

- Embed pinned, unmodified Source Sans 3 Regular and Semibold with its OFL notice; no system-font installation or runtime download.
- Increase body text to 16 points, secondary text to 14, and use real Semibold for buttons/headings/job titles.
- Keep both themes, compact header, wrapping controls, keyboard actions, Unicode/symbol fallback and minimum-window navigation usable.
- Make the embedded font license viewable in About and inspect actual light/dark native window captures.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-tray-shell`: readable embedded typography and retained layout/accessibility behavior.

## Impact

Shared presentation, font assets/notice, About, typography/widget tests and screenshots. No dependencies, configuration, networking, services or Claim plugin support changes.
