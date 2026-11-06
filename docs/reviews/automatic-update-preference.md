# Automatic update preference review

## Original behavior and reproduction

The original GeneralSettings defaults CheckForUpdates to true. ApplicationUpdateService disables timer checks separately from manual requests. The Rust service previously always scheduled startup/hourly work for configured feeds. New configuration/worker regressions failed against the missing preference APIs before implementation.

## Verification

Persistence tests exercise version-one/version-two defaults without rewriting, explicit false round-trip/restart, strict non-boolean/null/duplicate rejection, unchanged no-write behavior and keyboard checkbox toggling. Replacing the destination with a directory reproduces a real save failure; both standalone Settings and desktop tests retain the committed checkbox/policy and allow retry.

Worker regressions exercise saved-policy suppression before any check, manual checks while disabled, immediate enable, disable/re-enable during pending work, completion-relative hourly waits and stopped-service behavior. A review regression inspects the actual cancellation token after disabling and verifies it remains clear; the accepted check returns authenticated metadata that stays available without triggering another automatic check.

Desktop tests load a saved false preference before the first configured-service tick and verify zero checks, then toggle through actual Settings widgets. A held alert permission check is released after a preference-only edit and still delivers, proving the edit did not invalidate queued alerts. Jenkins refresh count, acknowledgement health, activity and server draft are preserved. Combined notification/preference edits keep their existing handling. Same-frame About navigation discards the departing checkbox save; About reports the selected policy independently of feed availability.

## Review conclusions

Inspected persistence-before-publication, scheduler transitions, source/cancellation ownership and desktop configuration reconciliation. A sole preference edit takes an explicit early path so existing alert invalidation/report reconciliation cannot erase unrelated work. The normal path still applies the new policy for combined edits. No additional production defect was found after targeted tests passed; the review adds explicit cancellation-token/retained-offer evidence.

Formatting and strict all-target/all-feature clippy pass. The complete clean coverage/native macOS gate passes: 10102 regions, 718 functions and 6670 lines, all 100%, without production-source exclusions. This is not branch coverage or Windows runtime evidence. The additional review regression also passes independently.

## Limits and next assessment

Disabling prevents future automatic admission; accepted work may finish its bounded networking and report a result. Manual checks still require a valid configured feed and retain the single slot. No publisher feed/key, downloads or installation is provisioned. Older strict binaries reject the new optional field until it is removed from a backup settings file; older files open without being rewritten by this version.

User-prioritized next cycle: improve font readability with a clearer regular-weight face, larger body type and stronger hierarchy, verified in actual light/dark native captures while retaining keyboard and narrow-window behavior. Claim plugin support remains excluded. Public update delivery, Windows/live Jenkins/login/notification verification and signed distribution remain outstanding.
