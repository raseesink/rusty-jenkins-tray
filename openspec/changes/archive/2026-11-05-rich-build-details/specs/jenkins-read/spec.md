## MODIFIED Requirements

### Requirement: Read Jenkins resources
The client SHALL fetch immediate child jobs (name, URL, class) from a server or folder and snapshots (name, color, queue state, last build, last successful build, last failed build) from a job using its JSON API. Build numbers, timestamps, durations, estimated durations, result, building state, URL, and description SHALL be retained when supplied. Last-build cause descriptions/user/upstream identities and culprit full names SHALL also be retained when supplied. Missing/null action, cause and culprit lists or null list entries SHALL be treated as absent metadata; unrelated action fields SHALL be ignored. Negative or unrepresentable estimates SHALL mean unavailable; invalid estimate types SHALL fail explicitly. Missing builds SHALL remain absent and unknown JSON fields SHALL be tolerated. Malformed JSON or incompatible required fields SHALL fail explicitly.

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

