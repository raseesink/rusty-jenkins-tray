## ADDED Requirements

### Requirement: Refresh native job tooltip independently

The tray tooltip SHALL reflect the current accepted report and acknowledgement-aware effective job statuses. Obsolete reports SHALL leave the tooltip unchanged. Cancelled batches and worker failure SHALL omit job details and retain the effective aggregate header. Changes in the job summary SHALL update the native tooltip even if the icon is identical. Animation frames SHALL NOT send unchanged tooltip text. Native tray update failure SHALL retain the existing visible-window recovery.

#### Scenario: Different failures with the same aggregate health
- **WHEN** an accepted refresh replaces a failed job with another failed job while aggregate health and animation are unchanged
- **THEN** the native tooltip changes to name the new affected job without reinstalling the icon
