# Verified artifact staging Specification

## Purpose

Verify release archive bytes against authenticated metadata and publish only a complete matching file without replacing existing user data.

## Requirements

### Requirement: Bound and authenticate streamed artifact bytes
Artifact staging SHALL require an existing verified release and stream a caller-supplied reader with at most a 65536-byte working buffer. It SHALL consume at most the authenticated byte size plus one overflow-probe byte, require exact size and SHA-256 of the complete archive, and reject truncation, excess bytes, digest mismatch and read failures. Interrupted reads SHALL be retried with control checks. No archive bytes SHALL be interpreted or executed.

#### Scenario: Endless oversized source
- **WHEN** the reader supplies more data than the authenticated size
- **THEN** staging fails after reading at most size plus one byte and publishes nothing

#### Scenario: Matching stream across chunk boundaries
- **WHEN** an exact matching stream arrives through arbitrary short reads and interrupted reads
- **THEN** it is verified independently of read chunk boundaries

### Requirement: Honor cancellation and signed validity through publication
The caller SHALL supply a cancellation token and current-Unix-seconds callback. Staging SHALL check them before filesystem work, before each read and before publication after synchronization. Observed cancellation or a time outside the signed publication-inclusive/expiry-exclusive interval SHALL fail without publication. No later read SHALL occur after the observed stop condition. Cancellation SHALL be cooperative between operations rather than claiming to interrupt a blocking read.

#### Scenario: Expiry or cancellation during transfer
- **WHEN** validity expires or cancellation is requested after partial reading or during final synchronization
- **THEN** staging is discarded and the destination remains unpublished

### Requirement: Publish complete verified artifacts without replacement
The destination SHALL be a caller-selected unused filename ending in `.zip` under an existing parent directory. Staging SHALL use a private unique temporary file beside it, synchronize verified bytes and publish without replacing any existing file, directory or symlink, including entries created during verification. Failures SHALL release temporary staging through ordinary cleanup and preserve existing destination contents. No success SHALL be reported for a partial or unverified file.

#### Scenario: Destination appears during verification
- **WHEN** another writer creates the destination after preflight
- **THEN** final publication fails without replacing that writer's data

### Requirement: Keep failure output limited and delivery claims explicit
Failures SHALL be fixed categories for destination, existence, read, size, digest, storage, cancellation or freshness without echoing reader/storage error text or paths. The API SHALL perform no network access or installation. Successful byte publication SHALL NOT imply ZIP structural safety, OS publisher signing, durability across power loss or immutability against later external writers. Documentation SHALL identify these limits and the need for later bounded transport and package/OS verification.

#### Scenario: Private reader error
- **WHEN** the reader fails with arbitrary private backend text
- **THEN** only the fixed read-failure category is returned and staging is discarded
