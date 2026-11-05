# Desktop controller settings review

Reviewed implementation `64f0f5c` against the new settings requirements and modified startup requirement. Inspected OS/explicit path precedence, store ownership, draft versus committed identity, normalized URL collisions, cancel/removal confirmation, persistence failure handling, selection relocation, report pruning, acknowledgement preservation and native fixture isolation. Inspected the actual settings-page viewport image retained in `docs/screenshots/controller-settings.png`.

Found and fixed two issues with failing regressions before each fix:

- A save could succeed while submitting its monitoring refresh failed, but the Settings page hid the monitoring error until returning to the monitor. Both pages now share monitoring-error and stopping-state presentation. The regression confirms saved disk/desktop state agree, the editor does not claim a save failure, and the worker error/stopping text appears on the current page.
- When refresh submission failed after a removal, the prior revision remained eligible and a queued old report restored removed jobs. A regression demonstrated those jobs reappearing. The desktop now rejects further reports once monitoring failure is latched, matching the explicit restart-to-reconnect contract, while native tray/lifecycle processing continues.

Validation: 103 default tests plus the separately invoked macOS native executable/window/tray smoke pass. Clean combined coverage is 2565/2565 regions, 189/189 functions and 1628/1628 lines (100% each), without shipping-source exclusions. Formatting, Clippy with warnings denied and strict OpenSpec validation pass. No branch-coverage claim; Windows runtime and live-controller behavior remain unverified.

Next priority is background project discovery and selection in Settings, including retained choices when a job temporarily disappears and stale discovery rejection after server switching/editing. Credential editing/explicit cleanup is another remaining settings feature. Native notification/sound delivery, richer job details/actions, startup/update handling and signed packaging remain part of the full reimplementation.
