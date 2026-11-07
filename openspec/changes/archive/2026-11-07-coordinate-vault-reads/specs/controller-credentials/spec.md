## ADDED Requirements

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
