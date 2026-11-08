# Desktop instance lifecycle Specification

## Purpose

Prevent cooperating desktop launches from creating competing monitors or settings writers for the same resolved configuration file.

## Requirements

### Requirement: Acquire exclusive session ownership before services
Ordinary desktop startup SHALL acquire nonblocking OS-backed exclusive ownership for the resolved absolute configuration path before opening configuration, credentials, workers or native tray/window services. Relative paths and existing symbolic-link aliases SHALL resolve to the same target. Missing parent directories MAY be created, but acquiring ownership SHALL NOT create or rewrite configuration content. Different settings targets SHALL remain independent. Failure to resolve or lock the target SHALL produce a redacted startup error without services.

#### Scenario: Competing launch for the same settings
- **WHEN** one desktop owns a settings target and another launch addresses that same target through an equivalent path
- **THEN** the second launch cannot open configuration or start monitoring, credentials or native services

#### Scenario: Distinct settings targets
- **WHEN** two launches specify different resolved settings files
- **THEN** each can independently acquire ownership

### Requirement: Retain ownership through shutdown and recover after exit
Ownership SHALL remain held through the native event loop and service teardown, release when its OS handle closes or its process exits, and not depend on PID markers or deleting a stale lock file. The lock artifact SHALL remain stable and never be truncated, unlinked or replaced during normal ownership release; a later launch SHALL recover ownership after normal or abrupt process termination. Unsupported lock artifacts such as directories or symbolic links SHALL fail explicitly without modifying their targets.

#### Scenario: Owner crashes
- **WHEN** the owning process terminates without application cleanup
- **THEN** a later launch can acquire the same target without removing a marker or trusting a stored PID

#### Scenario: Another settings target names an ownership artifact
- **WHEN** a configuration target resolves to a filename ending in .instance.lock, ignoring ASCII case
- **THEN** startup SHALL reject that reserved target before creating another ownership artifact or permitting a settings writer to replace the live lock inode

### Requirement: Distinguish duplicate background and interactive launches
A duplicate background launch SHALL exit successfully without accessing services or modifying settings. A duplicate interactive launch SHALL submit an idempotent Open request for the owning resolved settings target without reading configuration, credentials or starting services. Successful submission SHALL exit successfully; inability to submit SHALL fail explicitly with a redacted error. Neither duplicate mode SHALL shut down, retarget or change monitoring state in the owning session. Smoke mode SHALL use fixture-only services and SHALL NOT acquire or mutate real instance ownership or activation artifacts.

#### Scenario: Login launch races a running monitor
- **WHEN** a background launch finds its target already owned
- **THEN** it exits successfully without submitting a reveal request while the existing monitor continues unchanged

#### Scenario: User opens an already-running application
- **WHEN** an interactive launch finds its settings target already owned
- **THEN** it queues one coalesced reveal request and exits without starting another session

### Requirement: Consume only settings-scoped reveal requests
The owning session SHALL consume reveal requests for its resolved settings target and use its existing Open behavior to show/focus the same page without refreshing Jenkins, cancelling accepted work or changing configuration. Requests SHALL carry no project URL, executable command or credential payload. Repeated requests SHALL coalesce into one pending reveal; an unconsumed request MAY survive an owner exit and reveal the next session for that same settings target. Quit SHALL ignore reveal requests. Conflicting, symbolic-link or nonempty mailbox artifacts SHALL fail without following, overwriting or truncating them. A persistent mailbox failure SHALL be reported once without repeatedly stealing focus or releasing session ownership. Configuration targets ending in .instance.open, ignoring ASCII case, SHALL be rejected as reserved artifacts.

#### Scenario: Hidden owner receives a request
- **WHEN** the owner observes a pending request for its settings while not quitting
- **THEN** it removes the request and reveals the same session while retaining monitoring state and accepted work

#### Scenario: Quit owns the lifecycle
- **WHEN** a request is pending after Quit has been accepted
- **THEN** the session does not reopen or restart services

#### Scenario: Conflicting mailbox
- **WHEN** the mailbox path contains a symlink, directory or nonempty file
- **THEN** the conflicting artifact and its target remain unchanged and activation fails explicitly
