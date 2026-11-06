# Live Jenkins acceptance

## Purpose

Provide reproducible real Jenkins core API evidence using only a disposable, locally owned controller and synthetic jobs.

## Requirements

### Requirement: Explicit isolated controller ownership
The live acceptance test SHALL run only when explicitly selected, require local Java and pinned WAR paths, verify the WAR SHA-256 before execution, and verify the controller version after readiness. Default tests SHALL neither download nor launch Jenkins. It SHALL own a temporary controller home and process tree, bind HTTP only to loopback under a non-root context, disable inbound agents, and verify a unique fixture identity before sending test writes. It SHALL never accept a user-supplied controller URL or use user settings/native credentials. Readiness and action waits SHALL be bounded, and owned processes/state SHALL be cleaned up on success or failure.

#### Scenario: Missing or mismatched runtime
- **WHEN** the explicit test lacks required runtime inputs or the WAR differs from the pin
- **THEN** it fails before starting a controller or sending requests

#### Scenario: Failure during acceptance
- **WHEN** a test assertion unwinds after a controller was started
- **THEN** its owned process tree is stopped/reaped and its temporary home removed

### Requirement: Exercise production core API boundaries
Against the pinned real controller, acceptance SHALL verify anonymous and API-token reads/discovery, job display names and never-built state, selected-only polling and cancellation, observed successful/failed build completion and metadata, one-shot build submission, numbered running-build abort and exact observed queue cancellation. It SHALL verify subsequent observed outcomes rather than treating POST acknowledgement as final state. Anonymous POST rejection without CSRF preparation and success through the production crumb/cookie path SHALL both be established; API-token actions SHALL work with normal CSRF protection enabled. Incompatible production behavior SHALL gain a focused failing regression before correction without weakening destination confinement, explicit errors or no-replay behavior.

#### Scenario: Anonymous build with CSRF protection
- **WHEN** an unprepared anonymous POST is rejected and the production anonymous client submits the synthetic job
- **THEN** the client succeeds using the real crumb/session path and a completed build is subsequently observed

#### Scenario: Abort and queue cancellation
- **WHEN** the production client aborts an observed running build and cancels an observed blocked queue item
- **THEN** later controller observations establish that numbered build is aborted and that exact queue item is gone

### Requirement: Reproducible bounded evidence
Documentation SHALL state runtime versions/digests, explicit invocation, synthetic-controller permissions and cleanup behavior. Success output SHALL use fixed stages/version/counts rather than credentials, controller responses or user data. Evidence SHALL distinguish real execution from fixture-only assertions and identify platform/version/plugin scenarios not exercised. Existing 100% production line/function/region coverage and native gates SHALL remain required.

#### Scenario: Platform not executed
- **WHEN** the harness runs on macOS but no Windows host is connected
- **THEN** evidence records macOS execution without claiming Windows runtime or plugin-controller parity
