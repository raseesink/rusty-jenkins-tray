## ADDED Requirements

### Requirement: Reveal the owning running Windows session from a toast
While the owning Windows session is running, activation of a toast with a live registered callback SHALL queue an idempotent Open request for that same desktop session. The callback SHALL return without waiting for UI, filesystem or network work and SHALL accept no executable, project URL or credential payload. The event thread SHALL consume coalesced requests using existing Open behavior without refreshing monitoring, cancelling accepted work or changing the current page. Quit and alert-service stop/drop SHALL suppress pending and subsequent activation. Registration retirement SHALL prevent new requests from that registration. Disabling future alert delivery SHALL NOT by itself invalidate a user's explicit activation of an already-submitted OS notification.

#### Scenario: Click an alert while hidden
- **WHEN** a live Windows toast callback is activated while its owning session is hidden
- **THEN** the existing window receives one show/focus request with monitoring and accepted work retained

#### Scenario: Quit and activation share a callback
- **WHEN** Quit is accepted before activation consumption in the same event-thread iteration
- **THEN** the window does not reopen and later callback attempts are rejected

### Requirement: Bound native toast callback ownership
The Windows adapter SHALL register activation before showing a toast and retain at most 32 owned native callback registrations. Eviction, failed delivery and backend teardown SHALL retire the associated activation ticket and remove native event handlers. Registration/show/retirement failure SHALL be explicit without retrying or replaying the toast. An OS callback request SHALL NOT be described as proof of visible presentation, physical focus or cross-session relaunch.

#### Scenario: Registration window is full
- **WHEN** another toast is admitted with 32 retained registrations
- **THEN** the oldest registration is retired before the new one is shown and its retired callback cannot submit a new reveal

#### Scenario: Showing the toast fails
- **WHEN** native Show fails after activation registration
- **THEN** that registration is retired and the failure is reported without retaining an actionable callback or repeating delivery

### Requirement: Initialize notification permission on explicit Windows Allow
If Windows reports that the application's registered notification setting is missing, a read-only permission check SHALL report Not determined. Explicit Allow MAY initialize the setting by submitting one fixed, silent, popup-suppressed notification with no activation handler for the application's own current-user identity. The adapter SHALL remove only that notification from history and requery the OS for permission. An existing setting SHALL be respected and native operation failures SHALL be redacted. Ordinary permission checks and delivery SHALL NOT initialize the setting.

#### Scenario: Explicit Allow on a fresh Windows identity
- **WHEN** explicit Allow registers the application identity and Windows reports its notification setting is missing
- **THEN** one silent initialization notification is submitted and removed by its exact identity, tag and group, and the resulting OS permission is reported

#### Scenario: Query an identity before Windows has a setting
- **WHEN** Check permission finds a registered application identity whose Windows setting is missing
- **THEN** it reports Not determined without submitting a notification or changing registration
