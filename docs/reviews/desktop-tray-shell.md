# Desktop/tray shell review

Reviewed implementation `11b87c9` against all four desktop requirements and the design. Inspected worker revision filtering, native main-thread ownership, menu/click decoding, hidden-window logic, icon/tooltip sequencing, cooperative exit, configuration/credential boundaries, actual widget actions and the coverage script. Both retained app-only screenshots were inspected; the dark capture now waits for the theme to render before capture.

Found and fixed a user-visible monitoring failure: after a successful report, worker closure left the tray successful and potentially animating indefinitely. The new regression failed with Successful/building instead of Indeterminate/idle before the fix. Monitoring failure is now latched separately from the displayed error, floors effective health at Indeterminate and clears obsolete activity. Known Unstable/Failed health and raw report details remain intact, and a later tray error cannot erase the monitoring failure. The regression covers successful/unstable/failed histories and failure before any report.

Expanded the native close-request test to reopen on the next fresh input frame. It proves close-to-tray does not replay the close event and immediately hide a reopened window.

Validation: 93 default tests plus the explicitly invoked real macOS executable/window/tray smoke pass. Clean combined coverage: 2195/2195 regions, 160/160 functions and 1381/1381 lines (100% each), including shipping native adapter and executable, without project-source exclusions. Formatting, Clippy with warnings denied and strict OpenSpec validation pass. Coverage does not measure branches or prove every native event; Windows execution and live Jenkins remain unverified.

Next priority: editable server/project settings and a standard OS configuration path. The existing config/discovery/vault APIs need UI integration and credential edit/removal lifecycle wiring so users can configure monitoring without hand-editing JSON. Native notifications/sounds, richer job details/actions, packaging and Windows runtime proof remain part of the full goal.
