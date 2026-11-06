# Desktop controller settings

## Purpose

Let desktop users manage durable Jenkins controller settings and keep active monitoring consistent with accepted edits.

## Requirements

### Requirement: Resolve durable desktop configuration
Normal startup SHALL use RustyJenkinsTray/settings.json beneath the OS configuration directory unless an explicit configuration path is supplied. An explicit path SHALL take precedence even if the OS directory is unavailable. Missing files SHALL initialize empty without writing until an accepted edit. Invalid files or unavailable default locations SHALL fail explicitly without replacement. Smoke mode SHALL remain independent of user settings.

#### Scenario: First ordinary launch
- **WHEN** no configuration override or existing default file is present
- **THEN** the app starts empty and a later saved controller survives restart in the default location

### Requirement: Edit controllers in the desktop
The Settings page SHALL list controllers with labels, endpoints and monitored-project counts. Users SHALL be able to add a controller, edit its endpoint/label, cancel a draft and request removal. Saving SHALL reject blank labels and invalid or duplicate normalized endpoints. Removal SHALL require a separate explicit confirmation; cancelling it SHALL preserve settings. Errors SHALL be readable and contain no raw backend details.

#### Scenario: Invalid or duplicate edit
- **WHEN** a server edit contains a blank name, unsafe endpoint or collides with another controller
- **THEN** the draft remains editable and saved configuration remains unchanged

#### Scenario: Cancel removal
- **WHEN** the user requests removal and then cancels the confirmation
- **THEN** the controller and monitored choices remain saved

### Requirement: Publish only durable changes
Accepted edits SHALL use atomic configuration persistence and publish the new desktop configuration only after success. Save failures SHALL preserve the prior desktop/store state and show an explicit error. Endpoint/label edits SHALL retain relative project selections. Credentials SHALL NOT be copied to relocated endpoints or written into settings files.

#### Scenario: Storage failure
- **WHEN** the settings file cannot be replaced
- **THEN** monitoring retains the prior configuration and the user can correct or cancel the draft

### Requirement: Reconcile monitoring after settings edits
Successful controller changes SHALL request a fresh polling revision, reject superseded reports and immediately remove reports/tray contributions for removed or relocated controller identities. Unaffected rows and acknowledgements SHALL be preserved. A worker failure after a successful save SHALL remain explicit without claiming the save failed or rolling back durable settings.

#### Scenario: Remove while an old refresh finishes
- **WHEN** a controller is removed and its earlier report arrives
- **THEN** the removed jobs do not reappear in the window or tray

### Requirement: Paste controller drafts from the system clipboard
The native desktop SHALL enable OS clipboard integration on macOS and Windows so standard platform paste actions can insert externally copied text into focused Server URL and Server name fields. Paste SHALL update only the draft and SHALL NOT save, submit a build or initiate discovery until the user accepts the relevant action. Existing endpoint validation SHALL still apply on save. Clipboard content SHALL NOT be polled, logged or added to diagnostics.

#### Scenario: Paste an externally copied endpoint
- **WHEN** the user focuses Server URL and requests paste of a URL copied from another application
- **THEN** that text enters the draft and existing saved settings remain unchanged until Save server

#### Scenario: Paste into a server name
- **WHEN** the user pastes a display name into the focused Server name field
- **THEN** the name draft updates without changing the URL draft or persisted settings

### Requirement: Show saved servers awaiting project selection
The monitor SHALL show each configured server with zero selected projects, including its saved display name and endpoint, and explain that the server is saved but projects must be chosen in Settings before monitoring starts. This context SHALL remain visible before any refresh report and independently of job search. It SHALL NOT fabricate job/build health, select projects automatically or change settings.

#### Scenario: Restart after saving a server without selecting projects
- **WHEN** a user saves a server, quits and restarts with the same settings target
- **THEN** its saved name and endpoint remain visible on the monitor with a no-projects-selected explanation, and Settings retains the editable server

#### Scenario: Search cannot hide configuration context
- **WHEN** a job search matches no jobs while a saved server has no selected projects
- **THEN** the saved-server context remains visible alongside the job-search result message
