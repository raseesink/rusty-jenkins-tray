## ADDED Requirements

### Requirement: Preserve existing secrets during import
The vault SHALL offer conditional insertion for controller credentials and job build options that keeps an existing native payload unchanged and reports stored versus kept. Unreadable existing-entry state SHALL be an explicit failure, never absence. All cooperating vault saves/deletes/conditional insertions SHALL serialize in-process; native instances SHALL additionally share a per-user OS-backed mutation gate across settings targets. The existence check and conditional write SHALL hold that gate together. Gate failure SHALL fail explicitly without a vault mutation. External writers and older binaries that do not use this gate are outside the coordination guarantee.

#### Scenario: Existing native secret
- **WHEN** conditional insertion targets an existing entry
- **THEN** its exact payload is retained and the result reports kept

#### Scenario: Concurrent cooperating mutation
- **WHEN** another native session holds the shared mutation gate
- **THEN** mutation fails explicitly without overwriting its entry or deleting the gate artifact
