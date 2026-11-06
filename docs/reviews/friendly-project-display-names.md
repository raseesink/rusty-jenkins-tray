# Friendly project display names review

## TDD and behavior

Initial persistence/import tests failed because the flag was not retained
(`/private/tmp/rjt-friendly-data-red.log`); the HTTP regression failed because the
snapshot query omitted displayName (`rjt-friendly-http-red.log`). Checkbox and
actual-title regressions also failed before their implementation
(`rjt-friendly-checkbox-red.log`, `rjt-friendly-view-red.log`).

The client now requests and retains optional displayName exactly. Missing/null
values remain absent and invalid types fail explicitly. Version-one/old version-two
settings default off without rewriting; successful updates persist the boolean in
version two. The original JSON flag is supported through the existing explicit
preference replacement choice, and its obsolete compatibility notice is removed.
Stored legacy project alias text remains ignored in favor of accepted snapshots.

## Review findings

- Aliases replace only the known leaf, preserve raw folder/branch components and
  render as plain text. Tests cover surrounding whitespace, empty/null/absent,
  identical names, controls, the 512/513 Unicode-scalar boundary, empty paths and
  missing snapshots. Raw paths stay visible and searchable, and stale aliases keep
  the existing error indication. New accepted metadata without an alias falls back.
- The first collision test used equal friendly leaves under different parents.
  Strengthened it to two exactly identical full displayed titles, with distinct
  visible raw paths and independent URL-keyed navigation. Both still open their
  correct original project/build destinations. No production correction was needed:
  card IDs and action targets already use JobKey rather than title text.
- Presentation-only publication compares the complete configuration before taking
  its local fast path. Tests retain reports, polling revisions, acknowledgements,
  activity and pending build identities, including combined update-check edits.
  A held alert still delivers after a name preference change. A mixed server edit
  still requests ordinary polling; preference-only changes do not.
- Keyboard widget tests operate at 640x420 in both real desktop themes. Failed and
  suspended store writes preserve the committed preference and unrelated drafts;
  no-op edits do not create a settings file. Import tests confirm preference choices
  do not silently overwrite destination policy.

Actual native macOS fixture captures were inspected and retained in
`docs/screenshots/friendly-project-names-light.png` and `friendly-project-names-dark.png`.
They show friendly titles, raw paths, Unicode text, status and actions in both themes.
The fixture has no user settings/vault or live Jenkins connection.

## Verification and limits

Formatting and strict all-target/all-feature clippy pass. The full coverage/native
macOS gate passes with no production-source exclusions: 11,708 regions, 812 functions
and 7,715 lines, all 100% (`/private/tmp/rjt-friendly-coverage.log`). After that gate,
the stronger collision test and focused desktop suite pass against unchanged
production code; strict clippy also passes. This is not a branch coverage claim.

Windows runtime, real-controller display-name behavior, positive OS notifications,
actual login sessions and signed public delivery remain unverified. These names
change monitor presentation only; notification/activity labels retain raw names.
