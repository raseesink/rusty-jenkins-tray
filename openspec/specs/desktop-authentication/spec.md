# Desktop authentication

## Purpose

Let desktop users configure Jenkins authentication through the native secure store without blocking the interface or persisting secrets in settings files.

## Requirements

### Requirement: Manage saved-controller authentication in the background
For a saved controller, Settings SHALL show credential presence and allow creating/replacing username/token credentials and explicitly confirmed forgetting. OS secure-store reads/writes SHALL run on a background worker. Invalid input and unavailable/corrupt storage SHALL remain explicit and redacted. Failed storage operations SHALL NOT report success or downgrade to anonymous access. Presence checks SHALL NOT expose retrieved secret values to widgets.

#### Scenario: Replace credentials
- **WHEN** valid credentials are submitted for a saved controller
- **THEN** its native entry is replaced asynchronously and successful completion updates authentication presence

#### Scenario: Storage failure
- **WHEN** the secure store rejects a save or forget operation
- **THEN** Settings shows a redacted failure and does not claim the authentication changed

### Requirement: Protect credential drafts
Token entry SHALL be masked and credential fields SHALL start empty rather than prefill stored secrets. Owned credential drafts SHALL be zeroized on submission, controller changes, discard, leaving/hiding Settings and exit. Sensitive text-widget undo history SHALL NOT be retained across frames. Credentials SHALL NOT enter settings JSON, diagnostics or screenshots through unmasked token rendering.

#### Scenario: Switch controller with an unsaved token
- **WHEN** another controller is selected before credential submission
- **THEN** the draft is cleared and cannot become that controller's credentials

### Requirement: Apply successful changes to current monitoring
Successful credential save/forget completion SHALL invalidate outstanding discovery and request a new monitoring revision, so subsequent reads resolve current credentials. Obsolete presence results SHALL NOT replace a different controller's state. Controller edits/removal SHALL be blocked while a credential mutation is pending. Failure SHALL preserve the saved non-secret configuration and remain distinguishable from a configuration save error.

#### Scenario: Credentials change during monitoring
- **WHEN** credential replacement completes while an earlier refresh is in flight
- **THEN** the earlier report cannot replace the newly requested monitoring state

### Requirement: Make endpoint and removal policy explicit
Credentials SHALL remain scoped to the saved normalized controller address. Endpoint edits SHALL NOT transfer them. Server removal SHALL retain its address-scoped entry unless the user explicitly forgets it first; Settings SHALL explain this before removal. Forget SHALL target the saved address rather than an unsaved URL draft. File edits and credential operations SHALL NOT claim a shared atomic transaction.

#### Scenario: Forget before endpoint relocation
- **WHEN** credentials are forgotten while the URL draft points at another endpoint
- **THEN** only the original saved endpoint's credentials are deleted

### Requirement: Finish accepted mutations on exit
Quit SHALL reject new credential work, discard obsolete queued presence reads, finish already-accepted save/forget commands in order and join the credential worker before closing. The event thread SHALL remain responsive while an OS operation finishes. Worker panic/closure SHALL produce a typed failure rather than successful completion.

#### Scenario: Quit during credential save
- **WHEN** Quit is requested while a save is executing
- **THEN** the interface remains responsive and the application waits for that accepted operation before releasing its worker
