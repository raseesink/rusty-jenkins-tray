# Jenkins queue cancellation Specification

## Purpose

Provide explicit controller-scoped cancellation of an observed Jenkins queue item with exact identity and honest request outcomes.

## Requirements

### Requirement: Cancel one exact controller queue identity
The client SHALL accept a captured queue ID only in the range 1 through 9223372036854775807 and send one POST to the configured controller context followed by queue/cancelItem?id=<decimal ID>. Invalid IDs SHALL fail explicitly before any networking. Queue cancellation SHALL NOT use a job build endpoint, abort a numbered build, substitute another ID or send project build tokens or cause fields.

#### Scenario: Controller with a context path
- **WHEN** cancellation is requested for queue ID 42 on a controller rooted at /jenkins/
- **THEN** the client sends exactly one POST to /jenkins/queue/cancelItem?id=42

#### Scenario: Unsupported queue ID
- **WHEN** cancellation is requested for zero or an ID above the signed 64-bit maximum
- **THEN** it fails with an invalid-ID error without a crumb request or POST

### Requirement: Reuse bounded controller authentication without replay
Cancellation SHALL retain the existing controller API-token authentication or anonymous crumb/cookie preparation, bounded preparation validation, TLS verification, timeouts and refusal to follow redirects or retry transport failures. Preparation failure SHALL prevent the POST. Errors SHALL exclude credentials, response bodies and crumb values.

#### Scenario: Anonymous controller requires CSRF protection
- **WHEN** anonymous preparation returns a valid crumb and session cookie
- **THEN** the single cancellation POST carries both without controller credentials or build options

#### Scenario: POST response is lost
- **WHEN** cancellation may have been accepted but its POST response is lost or times out
- **THEN** the client reports an uncertain outcome without repeating the request

### Requirement: Distinguish acknowledgement from unavailable work
Only HTTP 204 SHALL acknowledge cancellation. HTTP 404 SHALL remain an explicit HTTP failure because the item may have left the queue or may be unreadable; it SHALL NOT imply successful cancellation or abort. All other statuses, including 200, 202 and redirects, SHALL remain redacted HTTP failures. Acknowledgement SHALL NOT rewrite monitored build or queue state.

#### Scenario: Queue item is no longer available
- **WHEN** Jenkins returns HTTP 404
- **THEN** the client returns that failure and never cancels a replacement or aborts a running build

#### Scenario: Login redirect
- **WHEN** the cancellation endpoint returns a redirect
- **THEN** the client reports its status without following the Location or sending a second request
