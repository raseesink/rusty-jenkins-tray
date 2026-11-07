# Durable desktop theme review

Implementation: `3d2679e`, reviewed 2026-11-08 on macOS arm64.

The existing Dark theme checkbox now commits an optional boolean preference before
publishing the effective theme. Desktop creation restores that preference before
rendering its first content. Version-one and missing-field version-two files load
light mode without rewrite; malformed types, null and duplicates are rejected.
Legacy import leaves the local theme intact even when replacing upstream
preferences, because those sources do not encode a compatible theme choice.

Configuration/widget regressions failed against the missing implementation. A
further regression actually failed when a direct session override was returned to
the already-saved theme: the unchanged setter path left the effective theme
unchanged. The implementation now restores the requested saved theme without a
write or refresh. Logs: `target/theme-red.log`, `theme-unchanged-red.log` and
`theme-reviewed-widgets.log`.

Review traced publication and ownership: temporary checkbox drafts never change
the palette before persistence; storage errors and import-suspended writes retain
the committed palette and show a fixed retryable error. Unchanged saves do not
write, and storeless sessions retain session-only behavior. Minimum-size keyboard
widgets exercise both themes, failed writes, retry and retained server drafts.
The review also verifies the first rendered palette from a reopened saved file.

Theme-only changes use local-only reconciliation, preserving polling revisions,
report/activity/acknowledgements and accepted work. A held alert still delivers
after the theme changes; an admitted build retains its captured identity and
completes. General settings reconciliation restores the committed theme too.
The typography regression now initializes its attached store with its chosen
theme, matching durable behavior instead of mixing contradictory session/saved
choices. Fixture screenshot changes remain session-only and normal native smoke
evidence masks are unchanged.

Formatting, strict all-target/all-feature Clippy and the complete instrumented
macOS suite pass. Foreground/background/prepared signed-bundle native smokes and
the signed-bundle alert permission query pass. Strict production coverage is
9,345/9,345 lines, 977/977 functions and 14,164/14,164 regions (100% each),
without exclusions or threshold changes. Branch coverage is not measured.
Log: `target/theme-full-coverage.log`. The final strengthened widget assertions
are checked separately without another production-source change.

This portable preference cycle does not establish actual Windows Wgpu execution,
positive publisher verification, login sessions or notification presentation and
activation. Those changes/gates remain open. No source export was attempted after
the existing GitHub push rejection.
