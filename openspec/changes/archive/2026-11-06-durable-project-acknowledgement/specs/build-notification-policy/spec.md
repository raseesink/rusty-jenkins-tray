## MODIFIED Requirements

### Requirement: Acknowledge build or project
Users SHALL be able to acknowledge a fresh completed failed, unstable or aborted build, clear it, or acknowledge an entire currently selected project. The normal desktop SHALL save project acknowledgement across restarts, synchronize it before observing a new report, and display whether the project acknowledgement is saved. Hosts without a settings store SHALL retain session-only behaviour. Build acknowledgement SHALL remain session-only. Build acknowledgement SHALL expire on the next different build or result; project acknowledgement SHALL survive subsequent builds until cleared. Acknowledgement SHALL suppress matching notifications and normalize fresh tray health to successful. Build acknowledgement SHALL retain independent ongoing/stuck activity; project acknowledgement SHALL clear activity. Raw snapshots SHALL remain unchanged.

#### Scenario: New failed build after acknowledgement
- **WHEN** a user acknowledges a failed build and a newer failed build completes
- **THEN** the new failure is visible in the tray and may emit a still-failing event

#### Scenario: Saved acknowledgement on restart
- **WHEN** an acknowledged project is observed after restarting the desktop
- **THEN** fresh tray health is normalized and future matching events remain suppressed until acknowledgement is cleared

#### Scenario: Save fails
- **WHEN** saving or clearing a project acknowledgement fails or settings are suspended for import
- **THEN** the desktop shows a redacted error and retains both the prior effective acknowledgement and prior saved settings

#### Scenario: Acknowledgement changes locally
- **WHEN** a project acknowledgement is saved or cleared
- **THEN** the desktop updates effective tray policy without requesting a poll or resetting build history, and invalidates queued alerts only after success

#### Scenario: Clear a stale acknowledged project
- **WHEN** a saved acknowledged project has a monitoring error
- **THEN** its raw stale state remains visible and its saved acknowledgement can still be cleared
