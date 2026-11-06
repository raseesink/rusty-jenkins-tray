## ADDED Requirements

### Requirement: Direct monitor keyboard access
The visible, focused monitor SHALL support plain F5 and the platform primary modifier plus R to request background refresh, and the platform primary modifier plus F to focus its search without changing the query. The primary modifier SHALL be Command on macOS and Control on Windows. Plain Escape while search has focus SHALL clear its query and release focus. Other modifiers, key releases and repeated key-down events SHALL NOT trigger shortcuts. Refresh SHALL be admitted at most once per frame, including simultaneous button activation. Shortcut hints SHALL be discoverable from the Refresh and search controls without replacing their labels. Search focus SHALL remain reachable at the supported minimum window size in both themes.

#### Scenario: Refresh without moving focus
- **WHEN** the user presses plain F5 or Command/Ctrl+R on the active monitor
- **THEN** one refresh uses the existing worker revision lifecycle and repeated key-down events do not request additional work

#### Scenario: Find and clear
- **WHEN** the user presses Command/Ctrl+F with an existing query
- **THEN** the search field receives focus with that query unchanged, and a later plain Escape clears it and releases focus

### Requirement: Keyboard admission respects current navigation
Monitor shortcuts SHALL NOT execute while hidden, unfocused, quitting, on Settings/About, or while build-options, abort-confirmation or queue-confirmation dialogs are open. Same-frame navigation to Settings/About, hide or quit SHALL discard collected monitor shortcuts. Escape outside focused monitor search SHALL preserve other controls' ordinary handling. Shortcut handling SHALL NOT submit builds, save settings or change acknowledgement, report history or activity by itself.

#### Scenario: Navigation wins
- **WHEN** a monitor shortcut arrives in the same frame as navigation, hide or quit
- **THEN** navigation takes effect without the shortcut requesting refresh or taking search focus

#### Scenario: Dialog owns keyboard
- **WHEN** a build-options or confirmation dialog is open and the user presses a monitor shortcut
- **THEN** the monitor does not refresh or take search focus and the dialog remains responsible for its keys
