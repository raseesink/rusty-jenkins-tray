# Build activity and acknowledgement

`notifications::NotificationState` belongs to one monitoring session. Pass accepted `PollReport`s to `observe(report, settings)` and deliver the returned typed events through the eventual desktop adapter. Filter obsolete worker request IDs before calling this policy. Read `state.tray()` for acknowledgement-aware status; raw reports retain their snapshots and tray status unchanged.

The first fresh observation of each job seeds history silently. Later observed build numbers produce at most one Started event and one completion event. Completions between polls do not invent a start. History retains the previous completed result across a running build and read errors. Completion decisions use lastBuild result/building, falling back to job activity only when the building field is absent.

| Completed result | Previous completion | Event |
| --- | --- | --- |
| Failed | Failed | StillFailing |
| Failed | Other/absent | Regressed |
| Unstable | Failed | Improved |
| Unstable | Unstable | StillUnstable |
| Unstable | Other/absent | Regressed |
| Successful | Failed/unstable | Fixed |
| Successful | Other/absent | Successful |
| Aborted | Any | Aborted |

Unknown/not-built outcomes, absent build details, stale errors, cancelled batches and lower-number snapshots emit no completion. A lower-number response cannot roll history backward. Recreated jobs whose build numbers reset require removal/reselection to reset their session baseline. Concurrent builds may finish between reads; events describe only activity present in snapshots.

`NotificationSettings` defaults to enabled with no muted kinds. Disabling its master switch or adding kinds to `muted` filters delivery while still advancing history. Enabling notifications later does not replay old activity.

`acknowledge_build(key)` accepts a fresh completed failed, unstable or aborted build whose result matches current job health. It binds acknowledgement to the exact number/result. A different build/result expires it. This acknowledgement makes fresh tray health successful while retaining independent building/stuck flags. `clear_build_acknowledgement(key)` restores ordinary health immediately.

`set_project_acknowledged(key, true)` silences the selected project across builds and contributes successful/idle tray state until explicitly cleared. Both acknowledgement modes suppress matching notifications. `is_acknowledged` reports effective acknowledgement: errors or cancelled state always remain visible even when acknowledgement is stored. Recovery to the same build restores its acknowledgement. Deselection clears all history and acknowledgement for that controller/job key; reselection starts silently.

This is portable decision logic, with Poller integration tests. Native notification delivery, sounds, persisted preferences and desktop controls remain application work. Acknowledgements are session-only; they are not written to settings or the credential vault.
