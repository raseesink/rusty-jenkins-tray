## Context

See proposal.md. Original `ConfigurationService` reads JSON `jenkins.configuration` from roaming app data; `Configuration.xml` is dependency wiring. `Server`, `Project`, `GeneralSettings`, `NotificationSettings` and `CredentialsJsonConverter` define the persisted fields. Credentials are `[username, Base64(password)]`, not encryption. Original selections contain leaf names and absolute URLs, including nested jobs. Rust `Configuration` already validates endpoints/selections; `Credentials` and `BuildOptions` redact Debug and zeroize their owned secret strings.

## Goals / Non-Goals

**Goals:** A portable, deterministic decoder reusable by an explicit desktop preview/import workflow. No mutation during validation; preserve available project names without inventing missing folder labels.

**Non-Goals:** Desktop interaction, source file I/O, OS vault writes, installation of sounds or bypassing TLS. No automatic migration or Claim integration.

## Decisions

- Add a standalone `legacy_import` module exposing decoding from caller-owned bytes into a candidate plus controller credentials, per-job build options and a fixed set of compatibility notices. Reuse existing validated configuration/secret types. Do not implement Serialize; Debug is count-only so source labels, URLs and secrets do not leak through diagnostics.
- Strict typed serde structs recognize the original field names, reject unknown/duplicate fields and apply original constructor defaults for omitted settings (15 seconds, automatic updates enabled, other preference booleans false). Accept UTF-8 BOM because .NET text writers can emit it. Require a servers list. Enforce 4 MiB input, 128 controllers and 4096 total selections; reject rather than silently truncate.
- Normalize endpoints through the existing URL policy. Convert each absolute project URL to a selected relative reference only after same-origin/context validation. Reject controller-self selections, unsafe/traversing raw paths and normalized duplicate identities. Preserve each original `name` as one name component, including a branch slash, because the original does not store hierarchy components.
- Decode Base64 through the already transitively pinned base64 crate, declaring it directly. Retain transient secret fields and decoded buffers in zeroizing containers; construct validated Credentials/BuildOptions. Malformed Base64, UTF-8, credentials or options fail the entire candidate with a closed error category. No anonymous fallback or silent secret loss.
- Preserve refresh interval, update-check and native alert enabled/sound values without enabling OS permission. Surface notices for certificate bypass (including affected endpoint), nonempty custom sound paths, true unstable policy/window-icon/display-name flags and any persisted acknowledgement. Sound-only legacy delivery retains both switches with an explicit notice that Rust sounds require enabled desktop alerts. Claim state is accepted and ignored as explicitly excluded. Nothing is written, registered or fetched.

## Risks / Trade-offs

- Legacy passwords and source buffers are sensitive → caller owns and must protect input bytes; decoder-owned secret fields/explicit decoded buffers zeroize (not a claim about opaque parser/allocator scratch copies) and returned Debug is count-only. No JSON error text escapes.
- Missing legacy hierarchy labels → retain known leaf component and exact URL; later discovery may refresh display paths.
- Unsupported preferences → explicit notices, normal TLS validation and existing notification defaults; desktop confirmation must present these before persistence.
- Cross-store atomicity → intentionally deferred to the next persistence cycle; this API performs no writes and returns no partial candidate on failure.

## Migration Plan

Add API and fixture regressions without changing normal startup or Rust schema loading. Next cycle adds explicit file selection/preview/confirmation and conflict-safe persistence, with source preservation and vault failure handling. Removing this unused API rolls back this prerequisite without changing user data.
