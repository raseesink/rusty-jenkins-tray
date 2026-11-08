## MODIFIED Requirements

### Requirement: Distinguish duplicate background and interactive launches
A duplicate background launch SHALL exit successfully without accessing services or modifying settings. A duplicate interactive launch SHALL submit an idempotent Open request for the owning resolved settings target without reading configuration, credentials or starting services. Successful submission SHALL exit successfully; inability to submit SHALL fail explicitly with a redacted error. Neither duplicate mode SHALL shut down, retarget or change monitoring state in the owning session. Smoke mode SHALL use fixture-only services and SHALL NOT acquire or mutate real instance ownership or activation artifacts.

#### Scenario: Login launch races a running monitor
- **WHEN** a background launch finds its target already owned
- **THEN** it exits successfully without submitting a reveal request while the existing monitor continues unchanged

#### Scenario: User opens an already-running application
- **WHEN** an interactive launch finds its settings target already owned
- **THEN** it queues one coalesced reveal request and exits without starting another session

## ADDED Requirements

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
