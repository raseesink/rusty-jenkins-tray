## ADDED Requirements

### Requirement: Limit Jenkins transport customization

The Jenkins client SHALL own its request and TLS policy for all constructors. Trusted callers MAY supply additional root certificates for an individual client and choose system, direct, or explicit proxy routing through typed options. Additional roots SHALL augment system trust while preserving chain and hostname verification. The standard constructor SHALL use system trust and proxy behavior. Explicit options SHALL preserve redacted transport failures, redirect refusal, origin and context binding, and the existing authenticated read and one-shot write policies.

Additional roots SHALL require an HTTPS controller URL. An HTTP controller configured with additional roots SHALL fail validation before any request.

#### Scenario: Connect to a private Jenkins issuer

- **WHEN** a controller presents a valid certificate from an explicitly supplied root and its certificate matches the controller host
- **THEN** the client can read Jenkins through that verified connection

#### Scenario: Untrusted issuer or name mismatch

- **WHEN** a peer certificate has an untrusted issuer or its name fails to match the requested controller host
- **THEN** the client reports a redacted transport error before sending a Jenkins request
