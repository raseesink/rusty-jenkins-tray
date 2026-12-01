# Native desktop alerts

## Purpose

Notify users of fresh monitored build transitions through their operating system while keeping delivery, permissions and sound choices explicit and responsive.

## Requirements

### Requirement: Persist separate opt-in delivery preferences
Configuration SHALL retain desktop-alert enablement and system-sound choice, both off by default. Existing version-one/two files without this section SHALL load with those defaults. Valid changes SHALL persist atomically in version two; malformed/unknown delivery fields SHALL fail without overwriting settings. Settings SHALL provide immediate-save controls, retain sound choice while alerts are disabled, roll back failed saves with a redacted error, and avoid extra Jenkins polling for preference-only changes.

#### Scenario: Enable alerts and restart
- **WHEN** desktop alerts and sound are successfully enabled in Settings and the application restarts
- **THEN** the saved choices remain enabled independently of activity recording choices

### Requirement: Deliver only current filtered events
Desktop alerts SHALL consume only events emitted from accepted report revisions by the existing activity/acknowledgement policy and only while desktop delivery is enabled. Startup, stale/cancelled/obsolete/repeated snapshots, muted events and acknowledgements SHALL retain existing silence rules. Enabling delivery SHALL NOT replay history. Payloads SHALL contain bounded readable event, controller display label, hierarchical job and build number text without copying controller URLs, credentials or raw build descriptions. Platform markup SHALL be escaped.

#### Scenario: Hidden-window regression
- **WHEN** a new unmuted build regression is accepted while the window is hidden and alerts are enabled and permitted
- **THEN** one native notification request is submitted with job/build identity and the configured sound choice

#### Scenario: Re-enable delivery
- **WHEN** a completion is observed while alerts are off and delivery is later enabled
- **THEN** that completion is not replayed

### Requirement: Expose explicit platform permissions
The application SHALL offer check-permission, allow-notifications and test-alert actions, with visible unknown/not-determined/denied/granted states and redacted errors. Only explicit Allow activation SHALL request OS authorization or register the Windows notification identity. Startup, ordinary delivery and automated smoke SHALL NOT trigger a permission prompt. Permission SHALL be checked again before each send. macOS SHALL use the signed application bundle identity; Windows SHALL use the application's own registered current-user identity, never another application's identity. Permission denial or unavailable identity SHALL prevent sending and preserve in-app activity.

#### Scenario: Permission is denied
- **WHEN** a new eligible event arrives but OS permission is denied
- **THEN** no native alert is sent, activity remains recorded and the UI explains the denied permission

#### Scenario: Test from Settings
- **WHEN** the user explicitly activates Send test alert
- **THEN** a bounded fixture notification uses current sound preference without reading Jenkins or the credential vault

### Requirement: Bound asynchronous delivery and shutdown
Permission and send operations SHALL run off the event thread through a bounded queue. Queue overflow, native failures, timeouts and worker closure/panic SHALL be explicit and SHALL NOT retry or replay events. Preference/selection changes SHALL invalidate queued delivery, and Quit SHALL discard queued work, reject new requests and keep the interface responsive until any in-flight bounded operation is joined. An already-submitted OS notification cannot be recalled by this invalidation. A request accepted by the OS SHALL NOT be described as proof of visible/audible presentation.

#### Scenario: Disable during backlog
- **WHEN** alerts are disabled while an earlier send is in flight and further alerts are queued
- **THEN** queued alerts are discarded and the in-flight operation may finish without replay

#### Scenario: Quit during authorization
- **WHEN** Quit is requested during a bounded permission operation
- **THEN** the interface stays responsive until the worker finishes or times out and queued notifications do not send

### Requirement: Preview a local WAV explicitly

Settings SHALL accept an absolute local WAV path, using a drive letter and root directory on Windows, and offer an explicit Preview WAV action. The application SHALL play one instance at a time off the event thread, bound the playback operation, and report success or redacted failure. Preview SHALL neither request nor depend on OS notification authorization. The path SHALL remain session-only. Preview SHALL NOT change automatic delivery preferences.

#### Scenario: Preview with notifications disabled

- **WHEN** the user explicitly previews a playable WAV with notifications disabled
- **THEN** the file plays once and the UI reports the operation result without Jenkins activity

#### Scenario: Preview fails

- **WHEN** the chosen file is invalid, unavailable, or exceeds the playback deadline
- **THEN** the UI reports a retryable failure without including the path in the error

### Requirement: Save and play custom build sounds

Settings SHALL save or clear a local WAV path for each of failed, still failing, fixed and succeeded. Existing settings SHALL default to no saved paths. Edits SHALL save atomically and require no extra Jenkins refresh. Sound enablement SHALL be available with banners disabled, and saved paths SHALL survive disabling sound. Preview SHALL remain available independently.

A fresh accepted batch SHALL play at most one configured WAV when sound is enabled. It SHALL choose the first eligible configured outcome in the order still failing, failed, fixed, succeeded. A regression with a raw unstable result SHALL use the failed choice only when unstable-as-failed classification is enabled. Muted, acknowledged, repeated and superseded activity SHALL stay silent. Custom sound SHALL use the bounded worker and SHALL work independently of banner authorization. Banners from a batch with custom sound SHALL be silent. For batches without a matching path, the existing system sound choice SHALL apply to banners. Playback failures SHALL be redacted and SHALL NOT replay or substitute another sound. Preference edits and Quit SHALL invalidate queued automatic sound.

#### Scenario: Multiple outcomes with banners disabled
- **WHEN** an accepted batch produces a fixed event and a still-failing event with saved sounds and sound is enabled
- **THEN** only the still-failing WAV is queued and no banner permission is requested

#### Scenario: Old configuration
- **WHEN** a user with desktop sound enabled has no saved WAV matching a new event
- **THEN** the banner retains its system sound

### Requirement: Group simultaneous regressions into one native alert

When desktop alerts are enabled, two or more eligible regressions in the same accepted refresh SHALL produce one summary request. The summary SHALL report the total and include the first two controller, job and build identities in accepted event order, with an additional count when more are present. Payload text SHALL remain bounded and use the existing sanitization and platform escaping. A single regression SHALL retain its individual alert. Other event kinds SHALL retain individual alerts in their original order. Each eligible event SHALL remain individually recorded under existing Recent activity limits. Existing permission, filtering and custom sound rules SHALL apply.

#### Scenario: A refresh observes several regressions

- **WHEN** a refresh emits several eligible regressions and a recovery
- **THEN** one regression summary and one recovery alert are requested and all events remain individually visible in Recent activity

#### Scenario: Filtered and repeated regressions

- **WHEN** an acknowledged, muted, stale or repeated observation produces no eligible regression event
- **THEN** it contributes neither to the summary count nor to preview identities

### Requirement: Verify macOS Notification Center delivery explicitly

The project SHALL provide an opt-in macOS delivery probe that uses a temporary signed app with a distinct generated bundle identity and a silent fixture request. The probe SHALL check that identity before accessing notification permission, and SHALL avoid reading the user's app settings, Jenkins controllers and credential store. The probe SHALL use bounded operations, require the exact request identifier among delivered notifications before reporting delivery, and attempt removal of its exact pending and delivered request on success or failure. Automated verification of the signed probe bundle SHALL query permission without prompting or sending. Delivery evidence SHALL describe the Notification Center entry, with banner visibility, audibility and activation left to separate checks.

#### Scenario: Operator grants fixture authorization

- **WHEN** an operator explicitly runs the probe, grants its temporary app permission, and Notification Center lists the submitted fixture request
- **THEN** the probe reports the matching delivery and removes its owned notification

#### Scenario: Delivery stays unobserved

- **WHEN** macOS accepts scheduling but the exact request does not appear within the observation deadline
- **THEN** the probe reports a delivery failure and attempts cleanup of its owned request

#### Scenario: Automated check of the fixture

- **WHEN** the query-only native smoke inspects the isolated signed bundle
- **THEN** it checks its identity and authorization status without requesting permission or sending a notification
