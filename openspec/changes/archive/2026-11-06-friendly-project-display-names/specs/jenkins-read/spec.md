## MODIFIED Requirements

### Requirement: Read Jenkins resources
The client SHALL fetch immediate child jobs (name, URL, class) from a server or folder and snapshots (name, color, queue state, last build, last successful build, last failed build) from a job using its JSON API. Build numbers, timestamps, durations, estimated durations, result, building state, URL, and description SHALL be retained when supplied. Last-build cause descriptions/user/upstream identities and culprit full names SHALL also be retained when supplied. Missing/null action, cause and culprit lists or null list entries SHALL be treated as absent metadata; unrelated action fields SHALL be ignored. Negative or unrepresentable estimates SHALL mean unavailable; invalid estimate types SHALL fail explicitly. Queue IDs SHALL be requested and retained as optional unsigned 64-bit integers independently of queue stuck state and build health/history. Missing/null IDs SHALL remain absent; zero SHALL be retained as observed data without implying an actionable cancellation target. Negative, fractional, overflowing or nonnumeric IDs SHALL fail explicitly. Optional job displayName SHALL be requested and retained exactly when supplied as a string. Missing/null displayName SHALL mean absent; incompatible types SHALL fail with InvalidPayload. Missing builds SHALL remain absent and unknown JSON fields SHALL be tolerated. Malformed JSON or incompatible required fields SHALL fail explicitly.

#### Scenario: Folder children and encoded job
- **WHEN** a controller under a context path returns folder, multibranch, and leaf entries and a job URL contains an encoded slash
- **THEN** entries retain their classes and URLs, and snapshot requests preserve the context and encoding

#### Scenario: Never-built job
- **WHEN** last build references are null or absent
- **THEN** the snapshot contains no fabricated build history

#### Scenario: Optional build provenance
- **WHEN** the last build contains unrelated/null actions, a cause action and culprit names
- **THEN** known cause and culprit data is retained without rejecting absent optional metadata

#### Scenario: Unavailable estimate
- **WHEN** a snapshot reports estimatedDuration as -1 or null
- **THEN** the build remains readable with no estimated duration

#### Scenario: Observed queue identity
- **WHEN** a job snapshot includes a queue item with an unsigned integer ID, including the 64-bit boundary
- **THEN** the exact ID is retained while color, running state, stuck state and build history retain their existing meaning

#### Scenario: Optional queue identity
- **WHEN** the queue is absent/null or its ID is absent/null
- **THEN** no ID is fabricated and the snapshot remains readable

#### Scenario: Invalid queue identity
- **WHEN** a queue ID is negative, fractional, overflowing, or nonnumeric
- **THEN** the read fails with a redacted invalid-payload error

#### Scenario: Optional project display name
- **WHEN** a snapshot supplies a string displayName or omits/nulls that field
- **THEN** its exact string or absence is retained without changing job identity or health
