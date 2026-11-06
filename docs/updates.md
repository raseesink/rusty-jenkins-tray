# Release metadata contract

The portable `release::verify_release` API authenticates Rust release metadata offline. It does not check for updates at startup, schedule checks, contact a server, download or install anything. No real publisher key or update endpoint is provisioned. Existing development packages are still ad-hoc signed on macOS or unsigned on Windows; this module does not change their distribution status.

## Signing and trust

The caller supplies an independently trusted 32-byte Ed25519 public key, exact JSON bytes and a detached raw 64-byte Ed25519 signature. The signed message is the concatenation of:

1. ASCII `RustyJenkinsTray release manifest v1` followed by a single LF (`0a`).
2. The exact JSON file bytes, including every whitespace byte and any trailing newline.

Use ordinary Ed25519 on this message, not Ed25519ph or a signature on re-serialized JSON or a SHA-256 of the file. Verification uses the documented [ed25519-dalek 2.2.0](https://docs.rs/ed25519-dalek/2.2.0/ed25519_dalek/) `verify_strict` API. Do not trust a public key downloaded alongside metadata; metadata carries no key field. Fixture signing seeds in tests are public test data and must never be used as publisher keys. This checkout generates and stores no real release signing key.

Publisher key provisioning, secure private-key custody, rotation and revocation must be designed before public update rollout. A metadata signature authenticates the declared bytes; it does not verify package contents or replace macOS Developer ID/notarization or Windows publisher signing.

## Schema 1, stable channel

The [executable example](release-manifest.example.json) is a fixture with an intentionally historical validity interval and fictitious URLs/sizes/digests. Tests sign its exact bytes with a fixture-only key and verify at Unix second 1500. It is not a published release.

The JSON object has exactly `schema`, `application_id`, `channel`, `version`, `published_unix_seconds`, `expires_unix_seconds` and `artifacts`. All fields are required; unknown or duplicate fields, invalid types and trailing JSON fail. The application ID is `org.rustyjenkinstray.app`, schema is integer 1 and channel is `stable`. Release versions must be valid three-part SemVer without prerelease or build identifiers. Installed versions may contain either; comparison uses SemVer precedence and ignores installed build metadata. Stable `1.10.0` is newer than `1.9.0` and `1.10.0-rc.1`, equal to `1.10.0+local`, and older than `2.0.0`.

At most 65536 JSON bytes are accepted, checked before signature verification/parsing. The caller supplies current Unix seconds. Publication must not be in the future; expiry must be strictly after both publication and now, no more than 604800 seconds after publication. Expired/future metadata is an explicit error, never an up-to-date result. A wrong local clock can therefore prevent a check from succeeding. Installed version prevents downgrade offers, but replay of a still-valid signed manifest can delay discovery of newer releases until expiry. Publishers must renew and re-sign metadata at least weekly even when the app version is unchanged. There is no durable highest-seen release or timestamp state in this cycle.

Artifacts require exactly `target`, `format`, `url`, `size` and `sha256`. One to sixteen entries are allowed, with no repeated targets. Supported pairs are:

| Target | Format |
| --- | --- |
| `aarch64-apple-darwin` | `macos-app-zip` |
| `x86_64-apple-darwin` | `macos-app-zip` |
| `x86_64-pc-windows-msvc` | `windows-portable-zip` |

Each URL must parse as absolute HTTPS, use the standard port (443, explicit or implicit), and contain no credentials, query or fragment. Whitespace/control characters, backslashes, missing authority and any authority userinfo marker (even empty `@`) are rejected before parsing; the verifier does not accept browser-style repairs. Uppercase HTTPS schemes, `@` within a path and percent-encoded spaces in a path remain valid. Size is an unsigned integer from 1 through 2147483648 bytes. SHA-256 is exactly 64 lowercase hexadecimal characters representing the complete downloadable archive. All entries are validated even when another target is requested. Unknown targets/formats and invalid entries reject the entire manifest. Missing requested targets fail explicitly, including for older releases, so unavailable metadata is not mistaken for an up-to-date result.

## Verified result and later integration

A fully valid compatible release of greater precedence yields an immutable `VerifiedRelease` exposing version, target, parsed URL, size, digest and expiry. Equal/older precedence returns `None`; malformed installed versions fail. Errors are fixed categories and expose no payload, URL, key or dependency error text. The verifier has no ambient clock, I/O, process or network side effects.

Before integration, provision the pinned publisher root and feed endpoint through the release process. Transport must bound bytes before buffering, use appropriate timeouts, reject unsafe redirects and avoid sending Jenkins credentials. Revalidate freshness when using retained metadata, stream/verify the artifact's exact byte size and SHA-256 before extraction, enforce package/OS-signing identity, and keep monitoring responsive during manual/startup/hourly checks. Metadata verification alone is not update delivery, installation or proof of Windows runtime compatibility.

## Streaming archive verification and publication

`VerifiedRelease::publish_artifact(reader, destination, now, cancelled)` streams bytes supplied by the caller into a private temporary file beside an unused `.zip` destination. Its parent must already exist and be controlled by the caller; the method does not create cache directories or derive a filename from the URL. It uses a fixed 65536-byte buffer rather than holding the archive in memory. The authenticated metadata still limits archive size to 2 GiB.

Each read is capped at the remaining signed size plus one overflow-probe byte, and never exceeds the buffer. Short reads are supported and interrupted reads are retried. Success requires EOF, exact signed length and matching SHA-256 of the complete downloadable archive, not the executable digest inside a Windows package. Excess bytes are rejected before that chunk is written. Do not wrap the reader in `take(signed_size)`: that would hide extra bytes by manufacturing EOF. Any later transport must preserve the overflow probe and impose its own blocking-read deadline.

The current-Unix-seconds callback and cancellation `AtomicBool` are checked before filesystem work, before every read, after EOF and again after file synchronization immediately before publication. Time must remain within `[published_unix_seconds, expires_unix_seconds)`. This rechecks metadata retained since its initial verification; a clock rollback before publication or expiry during transfer fails explicitly. Cancellation is cooperative between operations and cannot interrupt a blocking reader or filesystem syscall. A concurrent time/token change after the final check is not transactional with publication.

Verified bytes are synchronized and published with no replacement. Existing files, directories and symlinks, including a destination created during reading or synchronization, are preserved. Read, size, digest, storage, cancellation and freshness failures discard staging through ordinary temporary-file cleanup. Errors contain fixed categories without paths or backend text. On Unix the native staging file has user-only read/write permissions; the caller must use a suitable private folder/ACL on Windows.

Advanced integrations can use `publish_artifact_with_storage` with a trusted `ArtifactStorage` implementation. Its contract requires private staging beside the destination, synchronization and non-replacing publication; the shared engine still enforces signed size/digest and control checks. The default `publish_artifact` always selects `NativeArtifactStorage`. Never select a custom storage adapter from downloaded metadata.

Success means matching bytes were published at that point. The module does not parse a ZIP, validate OS publisher signing, extract, install, contact a server or configure update checks. A subsequently modified file is no longer established by the earlier success; controlled storage and revalidation before installation remain necessary. Parent-path replacement by hostile writers and unusable-filesystem cleanup are outside the ordinary staging guarantee. File synchronization does not promise directory durability after power loss.
