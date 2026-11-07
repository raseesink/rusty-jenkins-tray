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
