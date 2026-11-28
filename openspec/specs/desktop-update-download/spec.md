# Desktop update download Specification

## Purpose

Let users explicitly save an authenticated compatible release archive while monitoring remains responsive and existing destination contents remain protected.

## Requirements

### Requirement: Explicit captured archive download
About SHALL offer Download verified archive only for a currently offered authenticated release and an absolute user-entered unused .zip destination. Admission SHALL capture that immutable release and destination once; later checks, offer expiry, navigation or draft edits SHALL NOT retarget accepted work. Invalid paths SHALL fail with fixed feedback, and busy/stopped services SHALL reject new work without queueing. Checking, page opening and fixture smoke SHALL NOT start downloads implicitly.

#### Scenario: New metadata arrives during transfer
- **WHEN** another check clears or replaces the offered release while an explicit archive transfer is pending
- **THEN** the accepted transfer keeps its captured version, artifact identity and destination

#### Scenario: Existing destination
- **WHEN** the chosen output already exists or appears during transfer
- **THEN** it remains unchanged and the download reports failure without replacing it

#### Scenario: Leave About and activate Download in one frame
- **WHEN** Back and an undispatched Download action are activated in the same input frame
- **THEN** About closes and no new archive transfer starts

### Requirement: Verify bytes on an owned background worker
Download SHALL use the existing isolated bounded HTTPS transport and exact signed size/SHA-256, freshness, cancellation and non-replacing private staging contract. Client construction, network/file work and synchronization SHALL run on one owned background worker. Pending, saved and failed states SHALL identify the captured version/destination locally, while error messages SHALL exclude remote URLs, credentials, backend/panic text and response bodies. Success SHALL mean verified bytes were published, not ZIP safety, OS signing or installation; no links, extraction or execution SHALL follow automatically.

#### Scenario: Bad archive or failed worker
- **WHEN** a transfer fails integrity verification, networking, storage or worker startup/execution
- **THEN** the UI reports a fixed failure without claiming a saved archive or blocking monitoring

### Requirement: Cooperate with cancellation and shutdown
A labelled Cancel download action SHALL signal only archive work and retain admission until its worker finishes. Monitoring cancel, navigation and hiding SHALL NOT cancel or replay accepted downloads. Quit and Drop SHALL signal cancellation, prevent new downloads and join owned work; the desktop SHALL remain responsive until accepted work finishes. Cancellation SHALL be described as cooperative: publication may already have completed, and a successful publication result SHALL remain truthful after a late cancellation request. Quit SHALL suppress late UI outcomes without promising removal of an already published file.

#### Scenario: Quit during a blocked transfer
- **WHEN** Quit is requested while the archive worker is still running
- **THEN** new work is rejected, the event loop continues and closes only after cancellation is signalled and owned work can be joined

#### Scenario: Cancellation races publication
- **WHEN** cancellation arrives after successful publication
- **THEN** completion remains a saved result or an already saved file during shutdown, rather than a claim that no file exists

### Requirement: Inspect the saved update package on request

About SHALL offer inspection after successful archive publication in the current session. Admission SHALL use that download's immutable authenticated release and destination. A newer offer or edited destination SHALL NOT change the package under inspection. The operation SHALL open a regular file and run existing offline signed-byte, freshness and package-structure checks against a private snapshot. It SHALL show a compatible package's version, platform and entry summary or a fixed redacted failure. Inspection SHALL NOT extract an application, approve its publisher or install it.

#### Scenario: The saved file changes
- **WHEN** the file at the captured path has been replaced with different bytes before inspection
- **THEN** inspection reports a fixed failure and leaves the file in place

#### Scenario: Another release becomes available
- **WHEN** About receives a newer offer after an archive has been saved
- **THEN** inspecting the saved archive still checks it against its own authenticated metadata

### Requirement: Own inspection through cancellation and shutdown

Inspection SHALL share one owned work slot with downloads and require explicit admission. Cancelling inspection SHALL retain the saved archive and allow retry after the worker finishes. Leaving About, hiding the window or cancelling Jenkins refresh SHALL NOT cancel accepted inspection. Quit SHALL cancel and join it while the desktop remains responsive. Back and an undispatched inspection action in the same frame SHALL close About before new work starts. Outcomes SHALL remain tied to the accepted archive and clear when a new download replaces the capture.

#### Scenario: Quit while inspecting
- **WHEN** Quit is requested while an inspection worker is active
- **THEN** cancellation is signalled, no new archive work is admitted, and the desktop waits for the worker before closing

### Requirement: Verify the saved package publisher on request

About SHALL offer a separate publisher check for the saved archive when the running build has a valid independent pin for its operating system. Unconfigured or invalid pins SHALL prevent the action. The check SHALL capture the saved release and path, revalidate the exact bytes in private preparation and run the native publisher policy against that same prepared package. The worker SHALL clean up its private tree before reporting a point-in-time verdict. The verdict SHALL be separate from structural inspection and SHALL neither launch nor install the app.

#### Scenario: Check a saved update against its pinned publisher

- **WHEN** a user explicitly checks the publisher of a saved archive in a configured build
- **THEN** About reports the captured package's publisher verdict, leaving the saved ZIP available

#### Scenario: Refuse an untrusted or replaced package

- **WHEN** a saved archive changes, its signed metadata expires, or the OS rejects its publisher
- **THEN** no publisher success is reported and the saved path is left in place

### Requirement: Manage publisher work with the other archive operations

The publisher check SHALL share the existing archive work slot and use its existing cancellation and shutdown ownership. About Back, Hide and monitoring cancellation SHALL preserve accepted publisher work. Quit SHALL cancel and join it and suppress late UI outcomes. Starting a new download SHALL clear the old verdict. Errors SHALL use fixed categories without paths, key material or tool output.

#### Scenario: Quit during a native publisher check

- **WHEN** Quit is requested while the native check is active
- **THEN** the worker receives cancellation and the desktop waits for cleanup without presenting late success
