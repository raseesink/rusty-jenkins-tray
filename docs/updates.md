# Release metadata contract

The portable `release::verify_release` API authenticates Rust release metadata offline. It does not check for updates at startup, schedule checks, contact a server, download or install anything. No real publisher key or update endpoint is provisioned. Existing development packages are still ad-hoc signed on macOS or unsigned on Windows; this module does not change their distribution status.

## Signing and trust

The caller supplies an independently trusted 32-byte Ed25519 public key, exact JSON bytes and a detached raw 64-byte Ed25519 signature. The signed message is the concatenation of:

1. ASCII `RustyJenkinsTray release manifest v1` followed by a single LF (`0a`).
2. The exact JSON file bytes, including every whitespace byte and any trailing newline.

Use ordinary Ed25519 on this message, not Ed25519ph or a signature on re-serialized JSON or a SHA-256 of the file. Verification uses the documented [ed25519-dalek 2.2.0](https://docs.rs/ed25519-dalek/2.2.0/ed25519_dalek/) `verify_strict` API. Do not trust a public key downloaded alongside metadata; metadata carries no key field. Fixture signing seeds in tests are public test data and must never be used as publisher keys. This checkout generates and stores no real release signing key.

Publisher key provisioning, secure private-key custody, rotation and revocation must be designed before public update rollout. A metadata signature authenticates the declared bytes; it does not verify package contents or replace macOS Developer ID/notarization or Windows publisher signing.

### Generate a draft from release ZIPs

Run the offline producer after finalizing the archives. Use the version
inside those packages, the intended HTTPS download URLs and a validity
interval of at most seven days.

```sh
published=$(date +%s)
expires=$((published + 86400))
cargo run --locked --bin release-manifest -- 0.1.0 "$published" "$expires" \
  aarch64-apple-darwin https://updates.example/mac.zip ./mac.zip \
  x86_64-pc-windows-msvc https://updates.example/windows.zip ./windows.zip \
  > release-manifest.json
```

Use one triple per target. The Intel macOS triple is `x86_64-apple-darwin`.
Check the command's exit status before using the redirected file. The command
checks the ZIP's version, executable architecture and structure, then emits
the size and digest of the complete archive. Keep the generated JSON and the
checked ZIP bytes exactly as produced. Prepare the message for the detached
signature with the trusted release signer using the existing prefix protocol.

```sh
{ printf '%s\n' 'RustyJenkinsTray release manifest v1'; cat release-manifest.json; } > release-signing-message
```

The producer checks package structure. OS publisher verification and feed
publication are separate release steps.

### Verify the exact inputs after signing

Supply the intended release version, the raw 64-byte detached signature and
the independently obtained Ed25519 public key as 64 lowercase hexadecimal
characters. List every signed target once, paired with its final local ZIP.

```sh
cargo run --locked --bin release-manifest -- --verify 0.1.0 \
  release-manifest.json release-manifest.sig "$release_public_key" \
  aarch64-apple-darwin ./mac.zip \
  x86_64-pc-windows-msvc ./windows.zip
```

Exit status zero confirms the signature, current validity, expected version,
complete target set, archive size and digest, and package structure. Failures
print a fixed error to stderr. Verification works offline on either desktop
platform and leaves the inputs intact. Publish the exact checked bytes.
Check OS publisher signatures and hosted assets separately.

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

Before public rollout, provision the pinned publisher root and feed endpoint through the release process. Transport must bound bytes before buffering, use appropriate timeouts, reject unsafe redirects and avoid sending Jenkins credentials. Revalidate freshness when using retained metadata, stream/verify the artifact's exact byte size and SHA-256 before extraction, enforce package/OS-signing identity, and keep monitoring responsive during manual/startup/hourly checks. Metadata verification alone is not update delivery, installation or proof of Windows runtime compatibility.

## Streaming archive verification and publication

`VerifiedRelease::publish_artifact(reader, destination, now, cancelled)` streams bytes supplied by the caller into a private temporary file beside an unused `.zip` destination. Its parent must already exist and be controlled by the caller; the method does not create cache directories or derive a filename from the URL. It uses a fixed 65536-byte buffer rather than holding the archive in memory. The authenticated metadata still limits archive size to 2 GiB.

Each read is capped at the remaining signed size plus one overflow-probe byte, and never exceeds the buffer. Short reads are supported and interrupted reads are retried. Success requires EOF, exact signed length and matching SHA-256 of the complete downloadable archive, not the executable digest inside a Windows package. Excess bytes are rejected before that chunk is written. Do not wrap the reader in `take(signed_size)`: that would hide extra bytes by manufacturing EOF. Any later transport must preserve the overflow probe and impose its own blocking-read deadline.

The current-Unix-seconds callback and cancellation `AtomicBool` are checked before filesystem work, before every read, after EOF and again after file synchronization immediately before publication. Time must remain within `[published_unix_seconds, expires_unix_seconds)`. This rechecks metadata retained since its initial verification; a clock rollback before publication or expiry during transfer fails explicitly. Cancellation is cooperative between operations and cannot interrupt a blocking reader or filesystem syscall. A concurrent time/token change after the final check is not transactional with publication.

Verified bytes are synchronized and published with no replacement. Existing files, directories and symlinks, including a destination created during reading or synchronization, are preserved. Read, size, digest, storage, cancellation and freshness failures discard staging through ordinary temporary-file cleanup. Errors contain fixed categories without paths or backend text. On Unix the native staging file has user-only read/write permissions; the caller must use a suitable private folder/ACL on Windows.

Advanced integrations can use `publish_artifact_with_storage` with a trusted `ArtifactStorage` implementation. Its contract requires private staging beside the destination, synchronization and non-replacing publication; the shared engine still enforces signed size/digest and control checks. The default `publish_artifact` always selects `NativeArtifactStorage`. Never select a custom storage adapter from downloaded metadata.

Success means matching bytes were published at that point. The module does not parse a ZIP, validate OS publisher signing, extract, install, contact a server or configure update checks. A subsequently modified file is no longer established by the earlier success; controlled storage and revalidation before installation remain necessary. Parent-path replacement by hostile writers and unusable-filesystem cleanup are outside the ordinary staging guarantee. File synchronization does not promise directory durability after power loss.

## Explicit HTTPS transport

`release::transport::UpdateClient` provides synchronous `check` and `download` operations for later background-service integration. Construct a `Feed` with safe same-origin standard-port HTTPS manifest and raw-signature URLs plus the independently trusted release public key. There is no built-in feed/key. Configured packaged builds call this API through the background service described below.

The client owns a separate reqwest transport: strict certificate and hostname verification, HTTPS only, no authentication/cookies/referer, no ambient proxies, no automatic retries/redirects or decompression, fixed `RustyJenkinsTray/<version>` user agent and `Accept-Encoding: identity`. It never uses a Jenkins client or vault. Trusted `NetworkOptions` may add certificate roots, DNS overrides and approved redirect origins, but cannot disable TLS checks or add credentials. Extra network roots establish TLS trust, not release-signature trust. Enterprise proxy support is not configured by this interface.

Only final status 200 and absent/identity Content-Encoding are accepted. A check reads at most 65537 manifest bytes and 65 raw signature bytes, rejects advertised excess Content-Length early, and requires exactly 64 signature bytes before authenticating. Invalid/unavailable metadata is an error, never an up-to-date result. Download requires existing verified metadata, rechecks its validity before networking, rejects a declared length different from the signed size and feeds the response directly through the artifact-staging contract above.

Manual GET redirects accept 301/302/303/307/308, at most three per resource. Targets must remain HTTPS on the standard port, without credentials/userinfo or fragments, on the original resource origin or an explicitly approved pure HTTPS origin (for example `https://release-assets.example`). Relative redirects and query-bearing CDN targets are supported; query-bearing CDN locations do not relax the initial signed URL rules. Missing/duplicate/empty/over-4096-byte Locations and browser-style URL repairs fail. Cookies and referer are never forwarded, including across approved origins. Error messages never include CDN query tokens or backend payloads.

One monotonic network budget is shared across all metadata/signature requests, redirects and body reads; artifact download gets its own budget. The default is ten seconds, with explicit nonzero values up to 300 seconds. Requests receive only the remaining budget, and checkpoints observe cancellation between requests/reads. Blocking calls and filesystem sync still require a worker thread; cancellation cannot interrupt an active syscall. Metadata body failures use fixed response-body errors, with observed cancellation/deadline taking precedence after the read; request/header timeouts use the fixed timeout category. Artifact body failures remain fixed artifact-read errors during staging. File synchronization is not governed by a hard network deadline.

Tests use real loopback TLS with ephemeral short-lived rcgen certificates and trusted DNS overrides for reserved `.test` names. Keys exist only in test memory. Tests verify certificate/hostname rejection, redirect origin/hop limits, raw response limits, shared deadlines, header/cookie isolation, signed checks and byte-verified publication. These transport tests do not establish a live publisher feed, Windows runtime or installation; separate worker/widget tests cover scheduling and desktop controls.

## Background desktop checks

Configured builds with automatic checks enabled check on their first desktop tick, then one hour after each result is observed, including failures. **Check for updates** on the monitor or About starts an immediate check using the same slot. A toolbar check opens About at **Application updates**. Both monitor layouts show a status link for unavailable, pending and completed checks. Activate it with the keyboard or mouse to see the full message and any authenticated new-version number in About. Viewing status leaves the current check or result in place. Pending checks do not queue additional work. Starting a check clears the previous offer. Expiry or a clock rollback before publication invalidates a retained offer. An error never means the app is up to date.

TLS/client construction, response reads and signature verification run on an owned worker. Monitoring, tray animation and navigation continue. **Cancel refresh** affects Jenkins only. Quit cancels the update worker, keeps the event loop responsive until bounded network work returns, joins it and discards late results. No links open and no archives download, extract or install as a side effect of checking.

Release builds pin these three inputs at **compile time**, all together:

- `RJT_UPDATE_MANIFEST_URL`: standard-port safe HTTPS manifest URL.
- `RJT_UPDATE_SIGNATURE_URL`: standard-port safe HTTPS raw detached-signature URL on the same origin.
- `RJT_UPDATE_PUBLIC_KEY_HEX`: independently trusted Ed25519 public key as exactly 64 lowercase hexadecimal characters. Weak public keys are rejected.

Supply these through the trusted release build environment before `cargo build --release --locked`. They are public trust inputs, not private signing material. The running app does not read these environment variables, fetch a key or take update trust from Jenkins settings. This wiring supports macOS arm64/x64 and Windows x64. Feed validation occurs before a check starts; TLS client construction remains on the worker.

With all inputs absent, the app reports **Update checks are not configured for this build**, disables manual checks and makes no update network requests. Partial/invalid inputs or unsupported targets produce a fixed configuration error, without falling back to the original app's feed. Fixture smoke remains unconfigured even for a configured executable. This checkout still has no real publisher feed or release trust root: public rollout, key lifecycle, renewed metadata freshness, OS publisher signing and verified installation remain outstanding.

Advanced host integrations may supply a trusted `CheckSpawner` through `UpdateService::with_spawner`. It must run the supplied task once on an owned background thread and return that thread handle, or return an error without running the task. Normal packaged builds always use the standard named thread implementation. This boundary permits testing OS thread-start failure without exhausting host resources. CheckSource implementations must keep blocking work bounded and observe the cancellation token. Neither boundary is selected from downloaded metadata.

## Automatic-check preference

Settings provides **Automatically check for updates**, saved immediately. It defaults to enabled, including for older settings without the field. Disable it to prevent startup/hourly checks; manual **Check for updates** remains available. An accepted check finishes normally and keeps its authenticated result. Enabling while idle schedules a check on the next tick; enabling during a pending check waits until one hour after that check completes. There is no extra queued request.

The setting takes effect only after persistence succeeds. A failed save shows an explicit error and keeps the committed checkbox/service policy for retry. A change solely to this preference does not refresh Jenkins, invalidate queued alerts or reset acknowledgement/activity/drafts. About describes the automatic policy separately from whether a publisher is configured. No production publisher feed/key is provisioned by toggling this setting.

## Save a verified update archive

When a configured build offers an authenticated compatible release, About shows
**Archive destination** and **Download verified archive**. Enter an absolute path
ending in `.zip` beneath an existing folder, then activate Download. The path must
be at most 4096 bytes and contain no NUL characters. Existing destinations are
never replaced. The actual [native preview](screenshots/verified-update-download.png)
uses synthetic metadata and a sample destination.

The owned background worker captures that release and destination once. Editing
the destination or checking for another release does not retarget an accepted
transfer. The captured version/path, pending status and fixed success/failure
feedback remain visible locally. Paths are not added to the support report.
Monitoring, tray animation, navigation and refresh cancellation remain independent.

The worker builds the existing isolated HTTPS transport with a 120-second network
budget and verifies signed size, SHA-256 and metadata freshness through private
non-replacing publication. No Jenkins credentials are used. A saved result means
matching bytes were published at that time. It does not certify ZIP structure,
OS publisher signing or installation; no link, extraction or execution follows.

**Cancel download** requests cooperative cancellation and holds the single transfer
slot until its worker returns. It cannot interrupt an active syscall or undo
publication that already completed. A successful result remains saved after a
late cancellation request. Quit requests cancellation and waits responsively to
join accepted work, suppressing late UI feedback; an already saved archive may
remain. Drop also cancels and joins. A failed or uncertain worker advises checking
the destination before retrying; no request is replayed automatically.

There is no automatic archive download: checking alone and opening About do not
start a transfer. Unconfigured builds and fixture smoke cannot offer a release.
Back takes precedence over a new download action in the same input frame.
A production feed, independently pinned publisher identities and real signed
release packages are required to deliver updates.

## Offline platform package inspection

Once About reports a saved archive, choose **Inspect saved package** to
recheck the file at the captured destination against that download's signed
metadata. The result shows the version, target platform and ZIP entry count
at inspection time. A later update offer or a destination edit does not change
the file selected for inspection. A missing, changed or expired archive is
reported with fixed feedback, and the file is left in place.

**Cancel inspection** signals the worker and allows another attempt once it
finishes. Inspection shares the download worker slot and continues when you
hide or leave About. Quit cancels and joins the worker. The checks described
below are structural and do not grant publisher trust or install the app.

`VerifiedRelease::inspect_package` is a blocking offline prerequisite for later
update preparation. It accepts a caller-supplied archive reader, current-time
callback and cancellation token. It reuses signed size/SHA-256/freshness checks to
publish a private temporary snapshot, then inspects only that owned snapshot.
Temporary data is removed on completion or failure. It does not reopen or modify
the caller's source, extract files, execute programs or contact a server.

The product package contract supports ordinary single-disk ZIPs with up to 4096
entries, 4 MiB of central-directory metadata and 1 GiB total expanded bytes.
ZIP64/multipart forms are rejected before building the indexed ZIP reader.
Executables are buffered for structural parsing up to 256 MiB; identity documents
are limited to 64 KiB; other bodies stream through a 64 KiB buffer. Local/central
headers and every body/CRC are checked, with cooperative control checks between
reads and entries. Stored and deflated entries are supported; encryption,
links/special files, duplicate/case-colliding names and file/parent conflicts fail.
Paths use relative ASCII slash components without traversal, empty components,
controls, backslashes, colons, trailing spaces/dots or Windows device names.

Windows packages must contain the fixed portable executable, manifest and README
under `RustyJenkinsTray/`. The manifest's product, app ID, version, architecture,
executable name and SHA-256 must agree with signed metadata and actual x64 PE
bytes. macOS packages must contain `Rusty Jenkins Tray.app`, its expected main
executable and scalar XML Info.plist, matching app ID, executable, package type
and both version values. The main Mach-O must have execute permissions and include
the requested arm64/x64 architecture. App resources/signature data and validated
ditto AppleDouble paths may be present, confined to the exact app-root component.
The plist must be one complete document with a `plist` root, and universal CPU
headers must agree with their embedded images. Binary/nested plist documents and arbitrary
external app layouts are outside this product package contract.

The returned summary contains target, version, entry count and expanded-byte
count. It establishes structural evidence at inspection time, not OS publisher
trust, notarization, Windows loader behavior or permission to install a later
reopened file. Preparation validates its own private input in the same pass that writes output;
installation must still perform platform verification. The desktop download action still
reports byte publication only; this inspection API is not yet an install action.

Trusted host integrations may use `inspect_package_with_storage` with an
`InspectionStorage` adapter. It must create private owned temporary storage and
open only the exact snapshot path published there. Ordinary callers use the
default native adapter; downloaded metadata never selects storage or readers.
The shared engine retains the same verification, limits and control checks.

## Owned private package preparation

`VerifiedRelease::prepare_package` revalidates signed archive bytes into a private
snapshot and writes the app during the same bounded inspection pass. It returns
an owned `PreparedPackage` only after every entry, identity and final control
check succeeds. Its path identifies the prepared app root; its summary is read
only. Dropping the owner removes the private snapshot and output. Errors,
cancellation, expiry and unwinding release open handles before ordinary cleanup.

The caller supplies no destination. Native storage creates new directories and
files beneath the private root, streams exact bytes, omits validated AppleDouble
metadata and synchronizes every completed file. Unix files receive ordinary
0644/0755 permissions without privilege bits. The existing inspection-only API
uses the same parser without writing app files. Trusted integrations can inject
`InspectionStorage` and `PreparationStorage`; archive metadata cannot select them.

Cancellation is cooperative between reads/entries and cannot interrupt a blocked
filesystem syscall. Temporary ownership is not immutable storage against another
process running as the same user, and cleanup is subject to filesystem behavior.
Structural preparation does not approve a publisher, install or launch the app,
or contact a network service. Native publisher verification and explicit delivery
remain separate prerequisites. The desktop download action continues to report
verified archive publication only.

## Native publisher verification

### Check the publisher of a saved update

In a configured build, choose **Check saved publisher** in About after saving
the archive. The worker rechecks the captured ZIP's signed identity and structure,
then applies the OS publisher policy to a private prepared copy. The result
describes that copy at the time of the check. The private copy is disposed of
before a verdict appears. Installation is a separate action outside this flow.

Supply the current platform's independent pin at compile time.

- macOS uses `RJT_UPDATE_APPLE_TEAM_ID`, a ten-character uppercase alphanumeric
  Developer ID team.
- Windows uses `RJT_UPDATE_WINDOWS_CERT_SHA256`, the 64-digit hexadecimal SHA-256
  digest of the Authenticode signing certificate's DER bytes.

These build inputs are separate from the Ed25519 manifest key. When the current
platform pin is absent or invalid, About still offers structural inspection and
shows that publisher trust is unconfigured. The native trust check can use OS
networking. Cancel publisher check signals the shared archive worker, and Quit
waits for its cleanup. Revalidate the actual bytes when using the archive later.

### Native verification API

`PreparedPackage::verify_publisher(policy, now, cancelled)` consumes the private
prepared owner. `PublisherPolicy::macos(team)` requires an exact ten-character
uppercase alphanumeric Developer ID team; `PublisherPolicy::windows(sha256)`
requires a 64-character hexadecimal SHA-256 digest of the signing certificate's
DER bytes. These are independently supplied trusted application inputs, never
identities learned from a downloaded manifest or package. There is no default
publisher or development-signature approval mode. Passing no policy fails closed.

On macOS, fixed system codesign verification requires complete strict signatures,
Apple Developer ID, the fixed application identifier and the configured team;
native execution assessment must also succeed. On Windows, the system Windows
PowerShell Authenticode check requires Valid status, an embedded Authenticode
signature and the exact signing-certificate digest. It does not accept catalog
signatures or a certificate display name/SHA-1 thumbprint. Windows system tool
resolution treats the host's SystemRoot environment as trusted operating context;
it does not search PATH or downloaded files. The built-in security module path
is explicitly scoped. The fixed script uses encoded-command transport and the
literal package path is passed separately as data.

Run this blocking API on an owned background worker. One 30-second monotonic
budget spans all native operations, with cancellation and signed freshness checks
between bounded I/O slices and before returning success. Each output stream is
limited to 4096 captured bytes. The child owner closes communication, kills and
waits on incomplete processes during error/unwind cleanup before the consumed
private package is removed. Native trust/revocation checks may use OS networking;
they do not use Jenkins credentials or request a trust-store change. Cancellation
cannot interrupt an arbitrary blocked kernel syscall.

Success returns a non-Clone `PublisherVerifiedPackage` retaining the same private
tree and structural summary until dropped. This is point-in-time evidence;
ordinary temporary ownership does not prevent same-user mutation. Later
installation must preserve/recheck its source. Verification never installs,
launches, replaces or publishes the app, and the desktop download action does not
invoke it yet. Actual positive publisher-signed release fixtures, Windows native
execution and the Windows final quality gate remain open in the active
`native-package-publisher-verification` change. Development signing and synthetic
adapter success are not public-release trust evidence.

For explicit native positive acceptance, set `RJT_PUBLISHER_FIXTURE_ZIP` to a
publisher-signed package matching this checkout's version and supported package
layout, and `RJT_PUBLISHER_FIXTURE_PIN` to an independently obtained public Apple
team ID or Windows signing-certificate SHA-256. Then run on the matching OS:

```sh
cargo test --test publisher_verification --locked actual_signed_package_requires_pin_and_rejects_private_tampering -- --ignored --exact
```

The test requires successful native approval, wrong-pin rejection, rejection after
private-tree tampering, owner cleanup and unchanged source bytes. It never signs
anything, launches the candidate or imports a certificate. Metadata uses public
synthetic signing material and a fixed fixture time to isolate native publisher
verification; this is not production-feed provisioning or live manifest freshness
evidence. The test remains explicitly ignored in ordinary runs. Missing fixture
inputs fail the explicit invocation; compilation or an ignored result is not a
positive acceptance result.
