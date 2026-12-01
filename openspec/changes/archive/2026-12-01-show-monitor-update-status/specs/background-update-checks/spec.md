## MODIFIED Requirements

### Requirement: Present authenticated outcomes without installing
Both monitor layouts SHALL offer a labelled keyboard-operable manual Check for updates action. The monitor SHALL present unconfigured, invalid configuration, checking and completed outcome text in the toolbar as a keyboard-operable route to update details. Toolbar controls SHALL remain reachable at the supported minimum window size in both themes. An admitted toolbar check or activation of its status SHALL open About with the Application updates heading and status in view and the update controls reachable after Back in tab order. The ordinary About route SHALL keep its own scroll position. Viewing the status SHALL preserve any current check or outcome and start no work. Same-frame Settings, ordinary About, project-picker navigation, Hide or Quit SHALL take priority over the toolbar update actions. If both update controls activate in the same frame, viewing details SHALL take priority.

About SHALL display unconfigured/checking/up-to-date/new-version/failure states and the same manual action. A new-version state SHALL require authenticated compatible metadata and display its validated version. Expiry or a clock rollback before publication SHALL invalidate a retained offer. Starting another check SHALL remove the old offer, and failure SHALL not preserve it as a current offer. Returned error messages SHALL exclude URLs, keys, backend/panic text and response bodies. Checking SHALL not download, open links, extract, install or change monitored build/tray health.

#### Scenario: Check from the minimum-size monitor
- **WHEN** a user activates Check for updates from either monitor layout at the minimum size with a configured, idle service
- **THEN** a single check starts and About reveals the Application updates heading and progress, including when automatic checking is disabled

#### Scenario: Review an unavailable or pending check
- **WHEN** manual checking is disabled due to feed configuration or an accepted check in progress
- **THEN** the monitor shows the reason and the user can open its update details with the keyboard without dispatching a request

#### Scenario: Review a completed automatic check
- **WHEN** a check completes while the monitor is open and the user activates its outcome
- **THEN** About shows the same outcome, including the authenticated version when available, and retains it even if Check for updates was also activated in that frame

#### Scenario: Navigate between update details and ordinary About
- **WHEN** the user opens a completed outcome, scrolls through About, returns to the monitor and reopens either About entry
- **THEN** the update entry reveals the outcome again and the ordinary entry resumes its own scroll position

#### Scenario: Departing monitor actions
- **WHEN** a higher-priority monitor destination or terminal action is activated in the same frame as a toolbar update action
- **THEN** the destination or terminal action takes priority and no toolbar check starts

#### Scenario: Retained offer expires
- **WHEN** the current time leaves the signed validity interval
- **THEN** the offer is removed and a freshness failure replaces it without claiming no update exists
