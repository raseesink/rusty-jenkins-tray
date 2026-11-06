# Legacy configuration decoder review

## Scope and TDD

Reviewed the original `ConfigurationService`, `Server`, `Project`, `GeneralSettings`,
`NotificationSettings` and `CredentialsJsonConverter` against the portable decoder.
Original JSON `jenkins.configuration` is separate from dependency-wiring XML and
from the older properties file. The decoder is a prerequisite for an explicit
preview/confirmation/persistence workflow; no desktop import command exists yet.

Initial source-format fixture tests failed before implementation with
`InvalidDocument` (`/private/tmp/rjt-import-red.log`). Happy/default/BOM fixtures
now retain nested project identity, known leaf/branch labels, multiple controllers,
preferences, protected controller credentials and project token/cause. Malformed,
unknown and duplicate JSON, invalid types/preferences, credential/options failures,
URL escape cases and exact/exceeded byte/controller/total-project bounds are tested.

## Findings and fixes

1. The shared URL parser repairs inputs such as `https:ci.example`. The decoder
   now requires the explicit authority delimiter and rejects control characters,
   backslashes and raw/encoded traversal before normalizing. New regressions failed
   before the correction (`/private/tmp/rjt-import-review-red.log`).
2. An extra slash immediately after controller context produced a relative key
   beginning with `/`, which could not survive a settings reload. Validate relative
   references before selection, and verify candidate non-secret settings round-trip
   through the real ConfigStore with no credential/token/cause/sound path in JSON.
3. Per-job set_selected calls repeatedly cloned prior selections. Stage one batch
   per controller and use shared selection validation, including empty/blank labels.
   The 4096-project boundary fixture remains accepted and runs substantially faster.
4. Original sound playback is independent of balloons; Rust sounds use enabled
   desktop alert delivery. Preserve both preference switches and expose an explicit
   sound-only compatibility notice without silently enabling balloons. The new
   regression failed with zero notices before the correction
   (`/private/tmp/rjt-import-sound-red.log`).
5. Base64 decoding uses a zeroizing output buffer, and owned credential/token/cause
   fields use existing zeroizing protected types. Candidate Debug reports counts;
   closed error categories do not retain input. Source buffers remain caller-owned.
   Documentation explicitly avoids claiming erasure of opaque parser/allocator
   scratch, OS/source files or caller copies. No candidate serialization exists.

Compatibility notices retain normal TLS validation and do not load custom sound
files, restore acknowledgements or enable excluded Claim integration. Malformed
secrets reject the whole candidate; no anonymous fallback or partial result escapes.

## Verification and remaining scope

Focused regressions, formatting and strict all-target/all-feature clippy pass.
The final full coverage/native macOS gate passes: 10,574 regions, 741 functions
and 6,977 lines, all 100%, without production-source exclusions. See
`/private/tmp/rjt-import-final-coverage.log`. The empty-label failure now uses
the shared batch validator, removing duplicated validation while testing real
transaction rejection. This closes the first run's uncovered error-propagation region.

This is portable fixture evidence. It does not establish desktop import, vault
persistence/rollback, actual source-file migrations, Windows runtime, live Jenkins,
positive OS notification delivery, login sessions or public release distribution.
The next cycle must present compatibility notices and secret counts before an
explicit decision, preserve the source and handle destination/vault conflicts
without overwriting existing user choices or claiming cross-store atomicity.
