# Jenkins read Specification

## Purpose

Supply typed job lists and build snapshots from Jenkins to discovery, polling, and tray health consumers.

## Requirements

### Requirement: Read Jenkins resources
The client SHALL fetch immediate child jobs (name, URL, class) from a server or folder and snapshots (name, color, queue state, last build, last successful build, last failed build) from a job using its JSON API. Build numbers, timestamps, durations, estimated durations, result, building state, URL, and description SHALL be retained when supplied. Missing builds SHALL remain absent and unknown JSON fields SHALL be tolerated. Malformed JSON or incompatible required fields SHALL fail explicitly.

#### Scenario: Folder children and encoded job
- **WHEN** a controller under a context path returns folder, multibranch, and leaf entries and a job URL contains an encoded slash
- **THEN** entries retain their classes and URLs, and snapshot requests preserve the context and encoding

#### Scenario: Never-built job
- **WHEN** last build references are null or absent
- **THEN** the snapshot contains no fabricated build history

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
