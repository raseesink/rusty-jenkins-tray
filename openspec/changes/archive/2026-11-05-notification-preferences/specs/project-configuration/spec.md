## MODIFIED Requirements

### Requirement: Persist versioned non-secret settings
The store SHALL load version-one JSON with default notification preferences and version-two JSON with explicit validated preferences, write version two after successful updates, initialize an empty configuration only for a missing file, and validate all controller/selection data when loading. Malformed JSON, unknown fields, unsupported versions and invalid semantic data SHALL fail explicitly without replacing the input file. The format SHALL have no password/token field and SHALL reject credentials, queries and fragments in endpoints/job URLs.

#### Scenario: Restart
- **WHEN** multiple controllers and selections have been saved and a fresh store opens the file
- **THEN** the same normalized settings and choices are restored

#### Scenario: Unsupported document
- **WHEN** a malformed, secret-bearing, unsupported-version or semantically invalid document is loaded
- **THEN** loading fails and the original bytes remain unchanged

