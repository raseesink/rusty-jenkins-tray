## MODIFIED Requirements

### Requirement: Start monitoring from saved configuration
The executable SHALL load a supplied configuration file or the standard OS settings file (initially empty if missing), use the native credential vault and background polling, and accept only updates matching the latest requested worker revision. Startup/configuration and worker failures SHALL be explicit and redacted. Refresh and cancel SHALL remain available without blocking the event thread.

#### Scenario: Obsolete refresh finishes
- **WHEN** a manual refresh supersedes an in-flight request
- **THEN** the old report does not replace current window/tray state

