# Review: native controller credentials

Reviewed implementation commit `43c81ee` against the four credential requirements, native-provider identity rules, redaction/absence handling, zeroizing ownership and vault-to-client authentication.

## Finding and fix

The initial account key used the normalized URL directly. [Windows Credential Manager target names are case-insensitive](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw), while Jenkins controller context paths can be case-sensitive. Saving credentials under `/Team/` could therefore make them available under `/team/` or overwrite that controller's pair.

Added a case-insensitive secure-store fixture independent of the vault encoding. Its regression failed before the fix: loading the lower-case context found the upper-case context's credential. Account keys now use `controller:` plus lowercase SHA-256 of the normalized controller URL's UTF-8 bytes. This preserves case distinctions on either native store and keeps account length fixed at 75 characters, including for long URLs. The fixed service makes provider target-name concatenation unambiguous within the application.

Added a known-vector wire-format assertion and a long-controller-URL test to protect identity compatibility. Extended the actual native smoke to save, distinguish and independently delete case-distinct controller contexts.

## Other checks

- Only read/delete operation NoEntry means absence/idempotent success; entry-construction failures never become anonymous access.
- Corrupt or unknown-field/version payloads fail explicitly; no raw backend details escape through public errors.
- Public credential Debug is redacted and serialization remains private to the encrypted-store payload.
- Application-owned secret/payload fields and HTTP client credential fields use zeroizing storage, including failed client initialization. Copies made internally by dependencies are outside this guarantee.
- Configuration, credential lifecycle orchestration and cross-instance operation ordering remain explicit application-layer responsibilities.

## Verification and limits

53 tests pass in the default suite; one explicitly invoked native smoke also passes. The macOS Keychain smoke verifies save, fresh-provider readback, replacement, deletion and case-distinct identities using disposable generated entries. Formatting, Clippy with warnings denied and strict OpenSpec validation pass. Local coverage is 839/839 regions, 55/55 functions, 504/504 lines (100% each), without project-source exclusions.

Windows native smoke is configured in CI but has not run; the case-insensitive fixture is not a claim of Windows runtime verification. Native desktop/tray UI and live Jenkins remain outstanding.

## Next assessment

Implement the polling worker using saved selections and the vault's client bridge: refresh on demand and 15 seconds after completion, cancellation, no overlapping refresh, stale/error status, and last-known build snapshots. Then add regression notifications/acknowledgements and the native desktop/tray shell, retaining real macOS/Windows runtime verification as a release requirement.
