## ADDED Requirements

### Requirement: Paste controller drafts from the system clipboard
The native desktop SHALL enable OS clipboard integration on macOS and Windows so standard platform paste actions can insert externally copied text into focused Server URL and Server name fields. Paste SHALL update only the draft and SHALL NOT save, submit a build or initiate discovery until the user accepts the relevant action. Existing endpoint validation SHALL still apply on save. Clipboard content SHALL NOT be polled, logged or added to diagnostics.

#### Scenario: Paste an externally copied endpoint
- **WHEN** the user focuses Server URL and requests paste of a URL copied from another application
- **THEN** that text enters the draft and existing saved settings remain unchanged until Save server

#### Scenario: Paste into a server name
- **WHEN** the user pastes a display name into the focused Server name field
- **THEN** the name draft updates without changing the URL draft or persisted settings
