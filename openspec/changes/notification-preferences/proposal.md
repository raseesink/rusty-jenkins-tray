## Why

The desktop drops emitted build events and always uses default notification filters. Users need durable event preferences and visible activity before OS alert/sound delivery is integrated.

## What Changes

- Persist the notification master switch and all eight per-event filters with atomic settings updates.
- Load existing version-one documents with defaults, write version-two documents with explicit notification settings, and reject malformed/unsupported documents without replacing them.
- Add immediate-save build-activity controls to Settings with explicit rollback/error feedback on failed persistence.
- Apply committed preferences to every accepted report, advancing muted history without replay when re-enabled.
- Retain at most 100 session activity events and show a readable recent-activity view with build/job identity. OS alerts, sound delivery and their permissions remain the next cycle; this UI does not claim those channels work yet.

## Capabilities

### New Capabilities
- `notification-preferences`: durable event filtering and visible bounded session activity.

### Modified Capabilities
- `project-configuration`: read version one with defaults and version two with notification preferences; successful updates write version two.

## Impact

Extends the existing non-secret configuration schema, desktop accepted-report handling, Settings UI and validation fixtures. Reuses the existing transition/acknowledgement policy without changing its event classification. No new dependencies or native delivery claims. The version upgrade is explicit; older binaries cannot read the new format.
