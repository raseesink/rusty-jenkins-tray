# Readable desktop typography review

## Scope and TDD evidence

The committed proposal replaces the thin stock UI type with embedded Source Sans 3
Regular/Semibold, larger body/secondary text and real heading/button weight.
The initial regression failed with `body text is too small: 13` before the shared
style changed (`/private/tmp/rjt-font-red.log`). Current focused typography and
640x420-point Settings/About interaction tests pass in both themes.

Unmodified font files and their OFL notice have pinned source provenance and
matching SHA-256 digests in `assets/fonts/source-sans-3/README.md`. The executable
embeds all three assets, and About exposes the copyright and full license.

## Review findings

- Font installation is per egui context. A host that has already rendered text
  defers egui font installation to the next pass. Selecting the named Semibold
  family before that pass would panic; preparation uses the active proportional
  fallback and requests repaint until installation is visible. Regression tests
  exercise this case and stable subsequent frames without rebuilding font data.
- Regular prepends the default proportional chain; Semibold prepends that chain
  with its distinct face. Monospace and symbol fallbacks remain present. Tests
  verify Latin accents, Greek, Cyrillic and the arrow symbol with both families;
  coverage of every script is not claimed.
- Explicit monitor/job/About titles now select the heading family. Body is 16
  points, secondary text 14, buttons 15.5 Semibold and default headings 21 Semibold.
  Settings/About scroll, keyboard activation and round-trip monitor navigation
  remain usable at the minimum size. Existing project selection tests scroll
  controls into view rather than assuming the old smaller font fits.
- Actual native macOS fixture light/dark captures were inspected and retained in
  `docs/screenshots/desktop-light.png` and `desktop-dark.png`. They show readable
  hierarchy, wrapping controls, search and separate job cards. These captures
  contain no user settings or credentials.

No further production defect was found in this review. The deferred-family safety
fix and scrolling regressions are included in the implementation.

## Verification and limits

Formatting, strict all-target/all-feature clippy and focused tests pass. The full
coverage/native smoke gate passes: 10,326 regions, 730 functions and 6,803 lines,
all 100%, with no production-source exclusions. The final run is recorded in
`/private/tmp/rjt-typography-reviewed-coverage.log`. A sandboxed
attempt failed because local loopback socket binding was denied, so the complete
gate is run with local fixture/native access.

Windows uses the same embedded assets/styles, but native Windows appearance and
runtime remain unverified. This cycle does not establish live Jenkins behavior,
positive OS alerts, actual login sessions or signed public distribution.
