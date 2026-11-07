# Controller credentials Specification

## Purpose

Persist Jenkins authentication in supported operating-system secure stores and supply credentials to monitoring without secret configuration files.

## Requirements

### Requirement: Native credential identity and persistence
The production vault SHALL use macOS Keychain on macOS and Windows Credential Manager on Windows, without a plaintext or process-memory fallback. Username/token pairs SHALL be stored together under service `RustyJenkinsTray.credentials.v1`. The account SHALL be `controller:` followed by the lowercase hexadecimal SHA-256 digest of the normalized controller directory URL's UTF-8 bytes. Save SHALL create or replace that controller's credentials. Different origins or case-sensitive context directories SHALL have independent entries. Relocation SHALL NOT implicitly copy credentials to a new endpoint.

#### Scenario: Normalized identity and replacement
- **WHEN** credentials are saved for a controller URL and loaded through its equivalent normalized URL
- **THEN** the same pair is returned, including after replacement and through a fresh vault instance on the same secure store

#### Scenario: Case-insensitive native target matching
- **WHEN** two controller context paths differ only by case and the secure store compares target names without case
- **THEN** credentials remain independent and deleting one does not delete the other

### Requirement: Explicit absence and storage failures
Load SHALL return absence only when the selected entry operation reports NoEntry. Delete SHALL succeed for an already-absent entry. Other entry-construction or secure-store failures SHALL return an unavailable error. Malformed, unsupported-version, unknown-field or invalid-credential payload bytes SHALL return a corruption error. Errors SHALL contain no raw backend error, username, token, payload or controller URL.

#### Scenario: Missing versus locked
- **WHEN** a controller has no entry
- **THEN** load returns absence and repeated deletion succeeds
- **WHEN** its store is locked or otherwise fails
- **THEN** load/delete/save return an explicit error rather than claiming absence or success

### Requirement: Protect credential values
Controller URLs SHALL follow the existing read-client URL policy before accessing storage. Credentials SHALL reject blank usernames/tokens, colons in usernames and control characters in either field. Valid Unicode and significant non-control text SHALL be preserved. Credential Debug output SHALL redact both fields. Owned credential strings and serialized/retrieved application buffers SHALL be zeroized when dropped. Public credential values SHALL NOT implement configuration serialization.

#### Scenario: Invalid input and diagnostics
- **WHEN** invalid credentials or a URL containing userinfo, query or fragment is supplied
- **THEN** it is rejected and diagnostics contain no secret values

### Requirement: Authenticate Jenkins client construction
The vault SHALL construct Jenkins clients with saved credentials or anonymous access for a genuinely absent entry. Invalid URLs, corrupt payloads and backend failures SHALL propagate as credential errors; Jenkins client setup failures SHALL remain distinguishable. Storage failure SHALL NOT silently downgrade to anonymous authentication.

#### Scenario: Authenticated and anonymous reads
- **WHEN** a client created from a saved pair reads Jenkins
- **THEN** it sends the exact expected Basic authorization value
- **WHEN** a client is created for an absent entry
- **THEN** it sends no Authorization header

#### Scenario: Store unavailable
- **WHEN** credential loading fails during client construction
- **THEN** client creation returns the credential error before making a Jenkins request

### Requirement: Preserve existing secrets during import
The vault SHALL offer conditional insertion for controller credentials and job build options that keeps an existing native payload unchanged and reports stored versus kept. Unreadable existing-entry state SHALL be an explicit failure, never absence. All cooperating vault saves/deletes/conditional insertions SHALL serialize in-process; native instances SHALL additionally share a per-user OS-backed mutation gate across settings targets. The existence check and conditional write SHALL hold that gate together. Gate failure SHALL fail explicitly without a vault mutation. External writers and older binaries that do not use this gate are outside the coordination guarantee.

#### Scenario: Existing native secret
- **WHEN** conditional insertion targets an existing entry
- **THEN** its exact payload is retained and the result reports kept

#### Scenario: Concurrent cooperating mutation
- **WHEN** another native session holds the shared mutation gate
- **THEN** mutation fails explicitly without overwriting its entry or deleting the gate artifact

### Requirement: Coordinate secure-store reads with mutations
All cooperating controller-credential and job-build-options loads SHALL serialize in-process with saves, deletes and conditional insertions, including calls through separate vault instances and background workers. Read-only access SHALL not create or acquire native mutation-gate artifacts solely to obtain this coordination. Conditional existence checks and writes SHALL retain one uninterrupted existing mutation guard without recursive acquisition. Identity, persistence, zeroization, explicit absence/error classification and native cross-process mutation protection SHALL remain unchanged. No delayed assertion, automatic replay or fabricated absence SHALL substitute for observing a native result. External writers and other processes' reads remain outside the process-local read coordination guarantee.

#### Scenario: A read overlaps an accepted mutation
- **WHEN** a cooperating load is requested while a secure-store mutation is executing in the same process
- **THEN** its native read waits until the mutation leaves the process coordination boundary and returns the observed native result with existing absence/error semantics

#### Scenario: A mutation overlaps an active read
- **WHEN** a cooperating mutation is requested while another native read is executing in the same process
- **THEN** the secure-store mutation does not execute concurrently with that read

#### Scenario: Read-only vault access
- **WHEN** a controller or job-options entry is loaded without a mutation
- **THEN** no native mutation-gate artifact is created or acquired by the read, and backend failures remain explicit

#### Scenario: Conditional import under coordination
- **WHEN** conditional insertion reads the existing entry while holding its mutation guard
- **THEN** it completes without recursive-lock deadlock and preserves the existing stored-versus-kept behavior
