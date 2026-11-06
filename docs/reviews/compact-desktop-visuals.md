# Compact desktop visuals review

## Scope and reproduction

The user requested removal of the tagline and its wasted space, better buttons and a softer, more colorful light theme. Reviewed the desktop renderer, shared styles, monitor/settings errors, existing interaction tests and real native fixture captures.

The new actual-widget regression failed before implementation because `Your builds, at a glance.` remained present. It now verifies its absence at 640/960-point widths, the retained toolbar/search controls, search above 140 points at normal width, keyboard Refresh dispatch, visible outer focus ring and round-trip theme toggling. Existing desktop regressions cover search, settings, acknowledgements and build/navigation action admission.

## Presentation

The title/status share one wrapping row. Warm stone light page surfaces and lighter cards replace the bright neutral canvas; dark mode uses slate surfaces. Standard egui controls retain text/accessibility/keyboard semantics with rounded borders and increased padding. Teal Refresh provides the primary action. No service, configuration or tray health policy changes.

Actual native macOS window captures were inspected in both themes and retained at `docs/screenshots/desktop-light.png` and `desktop-dark.png`. They show no tagline row, the compact controls and search, distinct card surfaces and retained status/build text. These are fixture windows without user settings or credentials.

## Findings and fixes

1. A fixed primary-button stroke overrides standard hover effects and weakens visible focus. Removed that override and added an outer keyboard-focus ring; the widget regression inspects painted output as well as keyboard dispatch.
2. Fixed red error text bypassed the new palette across settings/monitor pages. Error labels now use the theme's error foreground.
3. Added quantitative 4.5:1 contrast checks for ordinary/secondary/error/status text on page/card/field surfaces and white primary-button text. Both themes and every status color category pass. This supplements screenshot inspection; disabled controls and non-text borders are outside that assertion.

## Limits and next assessment

Native captures establish local macOS presentation only. Windows rendering/runtime, real login sessions, positive notification delivery, live Jenkins behavior and signed public distribution remain outstanding. The visual cycle does not provision an update publisher feed/key or enable automatic downloads. Next independent product work remains responsive manual/startup/hourly update orchestration, with explicit release trust configuration and safe unconfigured behavior. Public update delivery still requires publisher provisioning, signing and installation work.

## Final validation

Formatting, strict all-target/all-feature clippy and the full coverage/native macOS smoke gate pass. Production coverage has no exclusions: 9587 regions, 675 functions and 6304 lines, all 100%. The focused-ring regression was also checked with the ring temporarily removed: it failed on the missing painted ring, then passed after restoration. The new normal-width search-position assertion passes.
