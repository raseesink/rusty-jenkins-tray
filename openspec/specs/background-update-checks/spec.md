# Background update checks

## Purpose

Keep the desktop responsive while discovering authenticated compatible releases on startup, hourly and explicit user requests.

## Requirements

### Requirement: Use explicitly pinned publisher configuration
Packaged builds SHALL accept an all-or-none build-time manifest URL, signature URL and 64-lowercase-hex-character Ed25519 public key, validated before starting a check, rejecting weak keys. Only supported macOS arm64/x64 and Windows x64 targets SHALL be checked. Missing configuration SHALL report unconfigured without networking; partial/invalid configuration or unsupported targets SHALL report a fixed configuration failure. No runtime environment, downloaded key, Jenkins credentials or implicit legacy feed SHALL supply update trust. Fixture smoke SHALL remain isolated from public update traffic.

#### Scenario: Development build without a feed
- **WHEN** the application starts without publisher configuration
- **THEN** it shows that update checks are not configured and makes no update request

### Requirement: Schedule single background checks
When automatic checks are enabled, a configured session SHALL start one background check on its first tick and schedule its next automatic check one hour after the previous result is observed, after either success or failure. The saved automatic preference SHALL be applied before the first scheduling tick. Disabling automatic checks SHALL prevent later automatic work without cancelling an already accepted check, removing its outcome or disabling manual requests. Enabling while idle SHALL schedule a check on the next tick; enabling during pending work SHALL retain the one slot and schedule an hour after completion. Explicit manual checks SHALL use the same slot, clear old results and restart the completion-relative schedule only when automatic checks remain enabled. Pending checks SHALL not overlap, queue extra manual work or block monitoring/UI operations. Network/client creation and verification SHALL execute on the worker. Fixed transport/verification failures and worker panic/start failure SHALL not imply up-to-date status.

#### Scenario: Slow check and repeated requests
- **WHEN** a check is pending while manual/hourly checks are requested
- **THEN** no additional check starts or waits in a queue and monitoring remains responsive

#### Scenario: Disable and re-enable during pending work
- **WHEN** automatic checks are disabled then re-enabled while a check is pending
- **THEN** the accepted check finishes normally, no extra check is queued, and the next automatic check waits one hour after its completion is observed

### Requirement: Present authenticated outcomes without installing
The monitor SHALL offer a labelled manual Check for updates action that opens the result page. About SHALL display unconfigured/checking/up-to-date/new-version/failure states and the same manual action. A new-version state SHALL require authenticated compatible metadata and display its validated version. Expiry or a clock rollback before publication SHALL invalidate a retained offer. Starting another check SHALL remove the old offer, and failure SHALL not preserve it as a current offer. Returned error messages SHALL exclude URLs, keys, backend/panic text and response bodies. Checking SHALL not download, open links, extract, install or change monitored build/tray health.

#### Scenario: Retained offer expires
- **WHEN** the current time leaves the signed validity interval
- **THEN** the offer is removed and a freshness failure replaces it without claiming no update exists

### Requirement: Stop checks cooperatively on quit
Quit SHALL cancel pending checks, prevent new work, remove retained offers and suppress late results. The desktop SHALL continue painting until an accepted blocking operation returns and its worker can be joined, then finish shutdown without detaching a worker. Cancel refresh SHALL affect Jenkins monitoring only. Dropping the update service SHALL also cancel and join owned work.

#### Scenario: Quit during a check
- **WHEN** quit is requested while update networking is pending
- **THEN** the UI remains responsive, no new check starts and the late result cannot restore an offer or delay shutdown beyond completion of the accepted operation
