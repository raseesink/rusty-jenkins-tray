## ADDED Requirements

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
