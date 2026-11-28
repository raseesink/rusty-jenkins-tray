## ADDED Requirements

### Requirement: Open a monitored job action menu

The title of a job in either monitor layout SHALL open a contextual action menu on secondary click, Menu key or Shift+F10 with the title focused. Opening the menu SHALL keep compact disclosure intact. The menu SHALL be operable using the keyboard and dismiss on selection, Escape, or loss of the owning row. Only the current row SHALL own the menu, and it SHALL close on Hide, Settings, About or Quit.

Available actions SHALL match the card controls for project and console links, build options, run, abort, queue cancellation, acknowledgement and stop monitoring. A menu selection SHALL use the same safety checks and confirmations as the corresponding card action. Navigation away or a terminal action in the same frame SHALL discard collected job commands.

#### Scenario: Compact row menu
- **WHEN** a collapsed compact title receives a secondary click
- **THEN** the job menu appears and the compact row remains collapsed

#### Scenario: Keyboard command for a running build
- **WHEN** the user opens a focused job title's menu from the keyboard and selects Abort build
- **THEN** the application requests confirmation for the exact observed build of that job

#### Scenario: Menu target disappears
- **WHEN** an open menu's job leaves the visible report or is filtered away
- **THEN** the menu closes and dispatches no command
