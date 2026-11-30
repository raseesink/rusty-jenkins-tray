## ADDED Requirements

### Requirement: Navigate Settings by category

Settings SHALL provide a clearly selected, keyboard-operable selector for Servers and projects, Notifications, and General in the same order. The selector SHALL remain visible while the active category scrolls at the minimum supported window size in both themes. Servers and projects SHALL contain controller editing, authentication, and project selection. Notifications SHALL contain build activity preferences, desktop alert controls, and custom sound settings. General SHALL contain presentation, refresh, automatic update and login launch settings.

Settings SHALL start on Servers and projects and remember its selected category within the desktop session for ordinary Settings entry. Category navigation SHALL retain nonsensitive drafts, discard unsent credential drafts and server removal confirmations when leaving Servers and projects, and discard unconfirmed login changes when leaving General. Switching categories SHALL neither save settings nor request a refresh, and SHALL retain accepted background work. The original-settings import entry SHALL be available from each category. An open import SHALL use a dedicated view with category controls suspended, retain existing navigation and commit precedence, and return to the originating category after cancellation or dismissal. Returning to the monitor SHALL discard concurrent actions from the departing Settings view.

#### Scenario: Find preferences with the keyboard

- **WHEN** a user activates Notifications or General with the keyboard
- **THEN** only that category's controls appear below the selector and the selected category is visibly and accessibly identified
- **AND** the selector remains reachable while scrolling the category

#### Scenario: Return to Settings in the same session

- **WHEN** the user returns to the monitor after selecting General and invokes the native Settings command
- **THEN** Settings opens on General without writing settings or requesting a refresh

#### Scenario: Leave an edit or confirmation

- **WHEN** the user switches categories with an unsent credential draft, server removal confirmation, or login change confirmation
- **THEN** the unsent sensitive draft or confirmation is dismissed, nonsensitive server drafts remain available, and accepted work continues

#### Scenario: Open import outside Servers and projects

- **WHEN** the user opens original-settings import from Notifications or General
- **THEN** the import view replaces the category selector and its contents while the existing import guards apply
- **AND** cancelling the import returns to the originating category

#### Scenario: An edit arrives as the user returns to the monitor

- **WHEN** a Settings save action and Back to monitor activate in the same frame
- **THEN** the app returns to the monitor and the edit is discarded
