# Desktop theme preference

## Purpose

Keep the user's explicit light or dark desktop presentation across restarts without changing Jenkins monitoring or risking unsaved appearance state.

## Requirements

### Requirement: Retain an explicit desktop theme
Settings SHALL retain a boolean dark_theme preference, defaulting to false for new settings, version-one settings and version-two settings without the field. Opening older files SHALL NOT rewrite them. Successful saves SHALL preserve the choice and unrelated configuration. Invalid types, null and duplicate values SHALL fail explicitly without rewriting the source. Desktop creation SHALL restore the committed theme. Legacy configuration import SHALL preserve this local theme even when replacing supported upstream preferences.

#### Scenario: Restart in dark mode
- **WHEN** the saved preference is true and the desktop restarts
- **THEN** the desktop uses dark mode before its initial rendered content

#### Scenario: Older settings
- **WHEN** a valid existing settings file lacks the theme preference
- **THEN** it loads light mode without altering the file

### Requirement: Commit theme edits before presentation
The existing keyboard-accessible Dark theme checkbox SHALL persist the choice before changing the effective palette when a settings store is attached. Save failure or suspended writes SHALL retain the committed checkbox and palette and show a fixed retryable error. Unchanged saves SHALL NOT write. Sessions without a settings store SHALL support the existing session-only control. Theme-only edits SHALL preserve monitoring revisions, reports, acknowledgements, activity, pending actions and alert delivery without requesting a refresh.

#### Scenario: Failed theme save
- **WHEN** a theme change cannot be committed
- **THEN** the prior theme remains selected and effective and a visible error permits a later retry

#### Scenario: Change appearance while monitoring
- **WHEN** a theme change is committed while job state and acknowledgements exist
- **THEN** only presentation changes and the existing monitoring and delivery state remains intact
