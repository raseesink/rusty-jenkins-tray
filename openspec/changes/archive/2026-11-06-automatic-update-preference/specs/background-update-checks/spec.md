## MODIFIED Requirements

### Requirement: Schedule single background checks
When automatic checks are enabled, a configured session SHALL start one background check on its first tick and schedule its next automatic check one hour after the previous result is observed, after either success or failure. The saved automatic preference SHALL be applied before the first scheduling tick. Disabling automatic checks SHALL prevent later automatic work without cancelling an already accepted check, removing its outcome or disabling manual requests. Enabling while idle SHALL schedule a check on the next tick; enabling during pending work SHALL retain the one slot and schedule an hour after completion. Explicit manual checks SHALL use the same slot, clear old results and restart the completion-relative schedule only when automatic checks remain enabled. Pending checks SHALL not overlap, queue extra manual work or block monitoring/UI operations. Network/client creation and verification SHALL execute on the worker. Fixed transport/verification failures and worker panic/start failure SHALL not imply up-to-date status.

#### Scenario: Slow check and repeated requests
- **WHEN** a check is pending while manual/hourly checks are requested
- **THEN** no additional check starts or waits in a queue and monitoring remains responsive

#### Scenario: Disable and re-enable during pending work
- **WHEN** automatic checks are disabled then re-enabled while a check is pending
- **THEN** the accepted check finishes normally, no extra check is queued, and the next automatic check waits one hour after its completion is observed
