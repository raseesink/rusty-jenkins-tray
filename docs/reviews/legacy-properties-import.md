# Legacy properties import review

## Original format and TDD

Reviewed LegacyConfigurationService, PropertiesFile and PropertiesContainer from
`../jenkins-tray`. Group keys use brackets (`servers[0].url`), not dotted indexes.
Lines split at the first equals sign and trim both sides; only column-zero # and
blank lines are comments. There are no escapes/continuations. Repeated definitions
use the last value; true/1/yes are the only true boolean strings. Counts/references
use signed Int32 syntax. The old loader's window-icon and unstable defaults are
true, while native alerts/sounds remain false even when custom paths exist.

Initial decoder fixtures failed with InvalidDocument before implementation
(`/private/tmp/rjt-properties-red.log`). The source-format widget regression failed
because the choice was missing (`rjt-properties-ui-red.log`). Both now pass with
actual indexed mapping, protected Base64 credentials and explicit format selection.
JSON strictness and the original default read API remain unchanged.

## Review findings and fixes

1. Do not serialize a properties conversion through secret-bearing JSON. Build the
   existing typed Document directly and share candidate conversion instead. Keys
   and values borrow source bytes; owned credentials and decoded buffers retain
   zeroizing types. Candidate Debug/errors remain count-only/closed. This does not
   promise erasure of caller input or allocator/parser scratch copies.
2. Preserve actual old semantics while exposing data loss: repeated definitions and
   unused fields produce count-only notices. Tests verify effective last values,
   orphan password handling, excluded Claim fields, literal backslashes/inline #,
   later equals/Base64 padding and no private key/value text in the UI/diagnostics.
3. Different source defaults matter when choosing preference replacement. Preview
   previously showed counts/notices but not the replacement values. A regression
   failed on missing source preferences (`rjt-properties-preferences-red.log`);
   both formats now show refresh/update-check/display-name/alert/sound values before
   the explicit choice. Replacement remains opt-in.
4. Format is captured for owned background inspection, never guessed from filename.
   Changing it invalidates a preview; format/path edits are unavailable during
   inspection/commit. Added a real widget lifecycle regression to exercise format
   changes, failed JSON inspection and properties confirmation as one flow. Fixed
   the missing NodeT trait import in the new disabled-radio regression.
5. Shared limits/domain checks still reject the whole candidate: exact/exceeded
   byte/server/project bounds, numeric overflow/negative counts, required keys,
   references, unsafe URLs, duplicate identities and invalid secrets are tested.
   Both themes run keyboard confirmation at 640x420, preserve source bytes, retain
   existing vault entries and reload the committed non-secret settings.

Actual native macOS properties-preview captures were inspected and retained in
`docs/screenshots/properties-import-light.png` and `properties-import-dark.png`.
They use temporary fixture input, expose no secret values and never confirm a
native credential/settings write. The first full gate identified unexercised UI
format-change paths; the additional widget lifecycle test closes those regions.

## Final verification and limits

Formatting and strict all-target/all-feature clippy pass. The full coverage/native
macOS gate passes without production-source exclusions: 12,039 regions, 829 functions
and 7,905 lines, all 100% (`/private/tmp/rjt-properties-reviewed-coverage.log`).
No branch-coverage claim is made.

The adapter supports the original writer's UTF-8/BOM format, not general Java
properties or arbitrary encoding detection. Native Windows/user-file migration,
live Jenkins, positive OS alerts/login sessions and public distribution remain
unverified. Existing additive-conflict, conditional-vault, partial-failure and
cooperative-shutdown policies are unchanged; cross-store atomicity is not claimed.
