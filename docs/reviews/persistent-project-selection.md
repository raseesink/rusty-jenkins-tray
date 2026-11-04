# Review: persistent project selection

Reviewed implementation commit `3187606` against the five configuration requirements, original immediate-save/endpoint-edit behavior, shared URL validation, transaction rollback and actual filesystem persistence.

## Finding and fix

Opening an empty path was treated as a missing file and returned a writable empty store. A later update could reach atomicwrites without a valid destination filename. Added a regression test for empty/dot/parent paths; it failed before the fix. The store now rejects paths without a destination filename at open, returning the redacted Storage error.

Clarified the name-path specification to state explicitly that every component must be nonempty, matching the existing invalid-batch tests and implementation.

## Other checks

- Server edits retain relative selection identities instead of rewriting URL substrings; canonical duplicate endpoints cannot displace another server.
- Selection batches stage their map, and store updates stage the full configuration. Rejected mutations leave memory and existing bytes unchanged.
- JSON arrays preserve duplicate controller entries until validation can reject them. Unknown fields cannot silently introduce plaintext token/password storage.
- Atomic replacement stays in the destination directory; actual tests exercise overwrite/restart, relative filenames, parent creation, filesystem failures and concurrent complete-document reads.
- Post-rename sync failures and single-writer ownership are documented without claiming every error guarantees old on-disk bytes.

## Verification and limits

43 tests pass after review (12 configuration tests). Formatting, Clippy with warnings denied and strict OpenSpec validation pass. Local coverage is 670/670 regions, 37/37 functions, 404/404 lines, without project-source exclusions. Windows runtime and native credential/UI/tray behavior remain unverified.

## Next assessment

Implement native credential storage for macOS and Windows, keyed by normalized controller identity, with explicit absent/error behavior and no plaintext fallback. Then connect saved selections, credentials and Jenkins snapshots to a polling worker with manual refresh, cancellation, no overlap and a 15-second delay after completion. The UI and native tray shell remain required; these libraries alone do not complete the application.
