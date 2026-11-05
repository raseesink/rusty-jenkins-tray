## MODIFIED Requirements

### Requirement: Submit a bounded authenticated build request
The client SHALL POST to the validated selected job directory's build endpoint with delay=0sec, preserving controller context and encoded job paths. It SHALL use saved username/API-token credentials or genuine anonymous access, verify TLS and refuse redirects. Credential-store failure for controller credentials or job options SHALL prevent submission. Saved job token and cause SHALL be included as application/x-www-form-urlencoded POST fields, preserving Unicode and reserved characters, and SHALL NOT enter the request URL or error messages. Absent options SHALL retain existing request behavior. A job token SHALL NOT be treated as an API-token CSRF exemption; anonymous requests SHALL still prepare a crumb/session. Each explicit activation SHALL send at most one POST with automatic transport retries disabled. HTTP 201/202 SHALL mean accepted; other statuses SHALL remain explicit failures. A POST transport failure SHALL report an uncertain outcome rather than claiming no build was queued.

#### Scenario: Submit with API token
- **WHEN** the user runs a selected job with saved controller credentials
- **THEN** exactly one build POST contains the expected Basic authentication and the application reports acceptance only for 201/202

#### Scenario: Lost response
- **WHEN** Jenkins receives the POST but closes the connection before responding
- **THEN** the application reports an unknown outcome and does not retry automatically

#### Scenario: Foreign endpoint
- **WHEN** a requested job points outside the configured origin or context or contains credentials/query/fragment
- **THEN** it is rejected before any crumb or build request

#### Scenario: Job token and cause
- **WHEN** a selected encoded job has saved token/cause options
- **THEN** exactly one POST includes those encoded form fields for that captured job and retains the existing authentication and anonymous crumb rules

#### Scenario: Options vault unavailable
- **WHEN** loading saved job options fails or their payload is corrupt
- **THEN** no crumb/build request is issued and the failure does not fall back to token-free submission
