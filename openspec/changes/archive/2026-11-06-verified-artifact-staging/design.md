## Context

See proposal.md. VerifiedRelease has private authenticated fields and expiry but currently retains no publication timestamp. Existing packagers use NamedTempFile, synchronization and persist_noclobber; SHA-256 is already a dependency.

## Goals / Non-Goals

**Goals:** Incremental verification with bounded memory/read consumption, validity/cancellation checks, ordinary error cleanup and publication without replacement.

**Non-Goals:** HTTP, a real release root, ZIP parsing, extraction, OS signing, installation, hostile filesystem-writer defense or a crash-proof audit/download cache.

## Decisions

- Add `release::artifact` with a method on VerifiedRelease. Retain the authenticated publication timestamp privately so both bounds can be rechecked. Caller passes a Read trait object, a current-time callback and AtomicBool cancellation; no ambient clock or networking is introduced.
- Stream through one 64 KiB buffer. Limit each read to min(buffer length, remaining signed bytes plus one), rejecting overflow before writing it. Hash only accepted chunks, then require exact byte count and digest at EOF. Retry Interrupted reads through the main loop so cancellation/expiry still applies.
- Use a private temp beside the caller-chosen ZIP destination; require its parent to exist rather than invent cache directories. Write/sync/publish only in that directory. Use persist_noclobber rather than rename-with-replacement. Return success only after complete-byte publication; the path is not a permanent trust token.
- Check control before filesystem work, before every read, after EOF and after synchronization immediately before publication. Input deadlines remain the reader/transport's responsibility. An explicit trusted ArtifactStorage interface supports alternate controlled cache backends and deterministic stage/write/sync/publish and destination-race faults through the same production engine. The ordinary API always selects NativeArtifactStorage; custom implementations must honor private staging, synchronization and no-replacement publication. External tests authenticate real fixture metadata instead of constructing private verified values.
- Fixed errors discard backend strings. Tests construct real signed metadata, exercise fragmented and bounded/hostile streams and inspect isolated directories for cleanup. OS packager signatures remain unrelated to the SHA-256 of the outer archive.

## Risks / Trade-offs

- A blocking Read/file operation may stall despite cancellation → future transport needs bounded requests and background workers.
- Cancellation or time can change after the final check → publication follows that check; no transactional guarantee against a simultaneous token/clock change is claimed.
- External writers can later replace the output, rename parents or change trusted cache paths → callers must use a controlled directory and revalidate before installation; adversarial path mutation is outside this ordinary staging contract.
- File sync does not guarantee directory durability after power loss; cleanup depends on a functioning filesystem → document these limits and avoid claiming crash-proof delivery.

## Migration Plan

No settings/format migration or runtime wiring. Existing metadata/packaging remains compatible. The next transport cycle can feed a deadline-bound response reader into this method without buffering the archive in memory.
