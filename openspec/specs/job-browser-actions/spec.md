# Job browser actions

## Purpose

Allow users to investigate monitored Jenkins jobs through safe project and last-build console navigation from the desktop monitor.

## Requirements

### Requirement: Navigate to project and console
Each job card SHALL offer keyboard-accessible Open project and Open console actions that request the system default browser. Project navigation SHALL work without a snapshot. Console navigation SHALL use the observed last build number and SHALL be disabled when no last build is known. Stale snapshots SHALL retain navigation to that observed build.

#### Scenario: Investigate a nested job
- **WHEN** the user activates Open project for a folder job beneath a controller context
- **THEN** the browser request preserves the context and encoded job path

#### Scenario: Open observed console
- **WHEN** the last observed build is 42 and the user activates Open console
- **THEN** the requested URL ends with the job path followed by 42/console

#### Scenario: No build yet
- **WHEN** a job has no snapshot or no last build
- **THEN** Open project remains available and Open console is disabled

### Requirement: Provide contextual default navigation
Double-clicking a job title in either monitor layout SHALL request the observed build console when raw job status is failed, unstable, or building and a last build exists. Otherwise it SHALL request the project page. Acknowledgement SHALL NOT alter this decision. A single click SHALL NOT navigate.

#### Scenario: Acknowledged failure
- **WHEN** the user double-clicks the title of an acknowledged failed job with a known last build
- **THEN** the browser request targets that build console

#### Scenario: Healthy job
- **WHEN** the user double-clicks the title of a successful idle job
- **THEN** the browser request targets its project page

#### Scenario: Compact project disclosure
- **WHEN** the user double-clicks a compact job title
- **THEN** the first click toggles disclosure and emits no browser request, and the second click opens the contextual destination without toggling disclosure again

### Requirement: Constrain browser destinations
Navigation SHALL derive from the configured HTTP(S) controller and a relative selected job directory. It SHALL reject empty, absolute, root-relative, traversal, query, fragment and backslash job references, credential-bearing controllers and destinations outside the controller context. It SHALL NOT use API-provided build URLs or copy vault credentials into browser URLs. Invalid destinations SHALL disable navigation without exposing unsafe URLs.

#### Scenario: Untrusted build URL
- **WHEN** a snapshot supplies an external build URL
- **THEN** console navigation still uses the configured controller, job directory and build number

#### Scenario: Unsafe job reference
- **WHEN** a job reference attempts to escape the configured controller context
- **THEN** no browser request is emitted for that job
