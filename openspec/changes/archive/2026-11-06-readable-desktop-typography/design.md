## Context

See proposal.md. Shared presentation sets colors/spacing but leaves stock 13-point body/buttons and 10-point small text. egui 0.37 FontId has no weight selector, and RichText::strong only changes color. Native smoke already captures both themes; widget regressions exercise the 640x420 minimum and keyboard controls.

## Goals / Non-Goals

**Goals:** Readable self-contained font assets, real hierarchy, predictable fallback and usable small windows.

**Non-Goals:** User-selectable typography, global OS font installation, runtime asset downloads, service changes or additional platform compatibility claims.

## Decisions

- Vendor unmodified static Source Sans 3 Regular/Semibold TTFs and OFL notice from official adobe-fonts/source-sans commit 87b37a2daaed80fcb8e8ccb0085c4d72ddade12e. Record source/digests; embed bytes so packaged binaries need no font files or network. Expose the embedded notice in About for every distribution format.
- Prepend Regular to the existing proportional fallback chain; create a named Semibold family retaining that chain. Keep monospace/icon fallback. Use 16-point Body, 14-point Small, 15.5-point Semibold Button, 21-point Semibold Heading and 14.5-point Monospace. Explicit title sizes select the heading family rather than relying on strong color.
- Initialize fonts per context before desktop text. egui can defer a font change if earlier widgets already laid out text; use the proportional fallback for that pass and repaint, selecting the named Semibold family only once active. Avoid rebuilding font definitions every frame or breaking a host's first frame.
- Apply both theme styles through the existing shared presentation entry point. Retain wrapping toolbars/scrolling pages and inspect actual screenshots before deciding spacing adjustments. Test sizes, distinct face selection, representative Unicode glyphs, stable repeated frames, deferred initialization and keyboard/minimum-window behavior.

## Risks / Trade-offs

- Larger type can wrap controls or lengthen pages → verify narrow viewports and maintain scrolling, without shrinking text to pass tests.
- Custom families can panic before deferred initialization applies → choose the active fallback until the next pass and cover that path.
- Source Sans does not cover every script → preserve the existing fallback chain and state the actual tested Unicode scope.
- Font redistribution requires its notice → keep the unmodified license in assets and embed a viewable About disclosure.

## Migration Plan

No data migration. Reverting presentation and embedded assets restores previous typography. Windows uses the same assets/styles but still needs native Windows runtime proof.
