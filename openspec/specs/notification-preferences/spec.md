# Notification preferences

## Purpose

Retain user-selected build event filters across restarts and make accepted build activity visible in a bounded session log.

## Requirements

### Requirement: Persist explicit event preferences
Configuration SHALL retain a master enable switch and muted event kinds covering started, successful, regressed, fixed, improved, still failing, still unstable and aborted builds. Existing version-one settings SHALL load with enabled/no-muted defaults. Successful updates SHALL write version two with explicit validated preferences. Malformed preferences, unknown kinds/fields and unsupported versions SHALL fail without overwriting the source file.

#### Scenario: Upgrade existing settings
- **WHEN** a valid version-one file is opened and later changed
- **THEN** controllers/selections remain intact and the new version-two file includes the effective notification preferences

### Requirement: Edit preferences durably in Settings
Settings SHALL provide immediate-save master/per-event controls with readable event labels. Disabling recording SHALL preserve per-event choices. A failed save SHALL retain committed configuration, restore checkbox state and display a nearby redacted error. Preference-only edits SHALL NOT require an extra Jenkins refresh.

#### Scenario: Preference save fails
- **WHEN** a notification checkbox changes but persistence fails
- **THEN** recording continues with the prior committed preference and the UI shows the failure

### Requirement: Apply filters without replaying history
Every accepted worker report SHALL use the committed notification policy preferences. Muted/disabled events SHALL continue to advance history. Startup, repeated/stale/cancelled/superseded reports and acknowledged events SHALL retain the existing silence rules. Enabling a preference SHALL NOT replay activity already observed while muted.

#### Scenario: Re-enable after muted completion
- **WHEN** a build finishes while disabled and its unchanged snapshot is read after enabling
- **THEN** no delayed activity entry is added for that completion

### Requirement: Bound visible session activity
The desktop SHALL retain at most 100 emitted events, dropping the oldest first, and show readable recent activity with hierarchical job, controller, build number and event identity. Clearing the activity view SHALL NOT reset transition history or persist activity to settings. Activity is session-only; these controls SHALL NOT claim native desktop-alert or sound delivery.

#### Scenario: Clear activity and refresh
- **WHEN** the activity view is cleared and the same job snapshot is refreshed
- **THEN** the cleared event does not reappear
