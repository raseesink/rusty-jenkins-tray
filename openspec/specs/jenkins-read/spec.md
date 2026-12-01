# Jenkins read Specification

## Purpose

Supply typed job lists and build snapshots from Jenkins to discovery, polling, and tray health consumers.

## Requirements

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

### Requirement: Convert Jenkins health
Snapshot health SHALL use exact Jenkins colors: blue/green successful, yellow unstable, red failed, aborted aborted, disabled disabled, grey/notbuilt indeterminate, and unrecognized unknown. An `_anime` suffix SHALL independently indicate building. Queue stuck SHALL be retained independently; absent queue or stuck field SHALL mean false.

#### Scenario: Failed running build with stuck queue
- **WHEN** color is red_anime and queueItem.stuck is true
- **THEN** snapshot status is failed, building, and stuck

### Requirement: Bounded authenticated requests
The client SHALL support anonymous requests and preemptive Basic authentication with username/API token. It SHALL require a positive caller-supplied timeout, verify TLS certificates, reject redirects, and reject bodies larger than four MiB. It SHALL distinguish invalid URLs/configuration, HTTP status failures, transport failures (including timeout), malformed payloads, and oversized bodies without exposing tokens, credentials, response bodies, or requested URLs in errors.

#### Scenario: Rejected response
- **WHEN** a server returns 401, 403, 404, 500, a redirect, invalid JSON, a truncated body, or an oversized body
- **THEN** the corresponding explicit error is returned without response secrets

#### Scenario: Timeout
- **WHEN** the response does not complete within the configured positive timeout
- **THEN** the client returns a transport failure

### Requirement: Confine credential destinations
Configured and requested resource URLs SHALL be absolute HTTP(S), have a host, and contain no userinfo, query, or fragment. Resource URLs SHALL share the configured origin and remain inside its normalized path context. Missing terminal slashes SHALL be normalized before appending api/json. Rejected destinations SHALL cause no HTTP request.

#### Scenario: Foreign job URL
- **WHEN** a requested resource points to another origin or outside the Jenkins context
- **THEN** the client rejects it before sending credentials

### Requirement: Limit Jenkins transport customization

The Jenkins client SHALL own its request and TLS policy for all constructors. Trusted callers MAY supply additional root certificates for an individual client and choose system, direct, or explicit proxy routing through typed options. Additional roots SHALL augment system trust while preserving chain and hostname verification. The standard constructor SHALL use system trust and proxy behavior. Explicit options SHALL preserve redacted transport failures, redirect refusal, origin and context binding, and the existing authenticated read and one-shot write policies.

Additional roots SHALL require an HTTPS controller URL. An HTTP controller configured with additional roots SHALL fail validation before any request.

#### Scenario: Connect to a private Jenkins issuer

- **WHEN** a controller presents a valid certificate from an explicitly supplied root and its certificate matches the controller host
- **THEN** the client can read Jenkins through that verified connection

#### Scenario: Untrusted issuer or name mismatch

- **WHEN** a peer certificate has an untrusted issuer or its name fails to match the requested controller host
- **THEN** the client reports a redacted transport error before sending a Jenkins request

### Requirement: Observe Jenkins build parameter availability
A selected job snapshot SHALL request its property classes and optional buildable flag. The snapshot SHALL retain whether a property has the exact core Jenkins class `hudson.model.ParametersDefinitionProperty` and whether buildability is explicitly true or false. Omitted, null or unrecognized optional metadata SHALL leave other snapshot data readable. Parameter definitions and values SHALL NOT be retained.

#### Scenario: Positive parameter property
- **WHEN** a selected job includes the exact core build-parameter property alongside unrelated properties
- **THEN** the snapshot observes parameter availability and the supplied buildability flag without retaining definitions or values

#### Scenario: Optional property metadata
- **WHEN** the marker is absent or optional metadata has an incompatible shape
- **THEN** only an exact marker identifies a parameterized job and the rest of the snapshot remains readable
