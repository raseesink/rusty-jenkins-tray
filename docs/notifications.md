# Build activity and acknowledgement

`notifications::NotificationState` belongs to one monitoring session. Pass accepted `PollReport`s to `observe(report, settings)` and record the returned typed events in the desktop activity log. Filter obsolete worker request IDs before calling this policy. Read `state.tray()` for acknowledgement-aware status; raw reports retain their snapshots and tray status unchanged.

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

Enable **Treat unstable builds as failed for notifications** in Build activity
to group unstable and failed results when classifying future events. For
example, a failed build followed by an unstable build produces **Build still
failing**. The tray, job row and acknowledgement rules continue to use the
original Jenkins result. The choice defaults off and saves without a refresh.
Already accepted alerts keep their original event and continue to delivery.

`acknowledge_build(key)` accepts a fresh completed failed, unstable or aborted build whose result matches current job health. It binds acknowledgement to the exact number/result. A different build/result expires it. This acknowledgement makes fresh tray health successful while retaining independent building/stuck flags. `clear_build_acknowledgement(key)` restores ordinary health immediately.

`set_project_acknowledged(key, true)` silences the selected project across builds and contributes successful/idle tray state until explicitly cleared. Both acknowledgement modes suppress matching notifications. `is_acknowledged` reports effective acknowledgement: errors or cancelled state always remain visible even when acknowledgement is stored. Recovery to the same build restores its acknowledgement. Deselection clears all history and acknowledgement for that controller/job key; reselection starts silently.

Settings now persists the master/per-kind event filters using the version-two configuration format. The controls describe in-app activity recording; native desktop alerts and sounds use the separate opt-in delivery section described below. Preference-only saves update policy without requesting another Jenkins read. Failed preference saves keep the committed recording behavior and show a nearby error.

The desktop records only events from accepted report revisions, caps session activity at 100 by removing oldest entries, and exposes Recent activity with job/controller/build/event identity. Clear activity removes displayed entries without resetting deduplication history. See the actual [preference controls](screenshots/notification-preferences.png) and [activity view](screenshots/activity.png) rendered with fixture data.

Project acknowledgements persist in normal desktop settings before suppression changes. The card shows “Project acknowledgement saved”, including while stale, and offers Clear acknowledgement. Failed saves retain prior policy and show a redacted error. Project acknowledgements survive builds, restart and controller edits; deselection/removal discards them. Build acknowledgements and hosts without settings storage remain session-only. Imports discard legacy acknowledgement flags; acknowledge imported projects explicitly. No acknowledgement is stored in the credential vault. Native delivery is described below.

## Native desktop alerts

Settings now has a separate **Desktop alerts** section. **Show desktop alerts** and **Play notification sound** default off and persist independently of activity recording. Alerts use the enabled activity/event filters above. Turning alerts on does not replay previously observed events, and clearing Recent activity does not cause delivery again.

**Check notification permission** queries the OS without prompting. **Allow notifications** is the only action that asks macOS for permission or registers the app's Windows notification identity. **Send test alert** uses fixed test content and the current sound choice without contacting Jenkins or reading credentials. Denied permission must be changed in system notification settings. macOS requires the signed `.app` bundle; `cargo run` can monitor jobs but native alert operations report unavailable identity.

To audition a local sound, paste its absolute path into **WAV file path**
and choose **Preview WAV**. On Windows use a drive-rooted path. The five-second
preview uses the native audio player and works with desktop alerts disabled.
The preview field lasts for the current session.

To assign a WAV to a build outcome, open **Custom build sounds** in
Settings, select the outcome, enter the path and choose **Save WAV**.
Enable **Play notification sound** to hear the saved sounds even with
desktop alerts off. If several eligible events arrive in one batch, Rusty
Jenkins Tray chooses the first configured sound in this order: still
failing, failed, fixed, succeeded. Banners in that batch are silent.
Batches without a matching WAV retain the existing system sound behavior.
Both original configuration formats can bring over absolute WAV paths
when you choose to replace preferences. Imported paths from the other
platform remain editable.

Fresh accepted events are delivered on a background worker even while the window is hidden. If two or more builds regress in one refresh, a single alert shows the total, the first two affected jobs and the number of additional regressions. Recent activity keeps each eligible event separately. Notifications contain the event label and bounded controller display name/job/build text, without controller URLs, raw build descriptions or credentials. Windows XML is escaped. System sound requests can still be suppressed by OS settings or Focus/Do Not Disturb. OS acceptance is not proof a banner or sound was presented.

The command queue and result mailbox each hold at most 32 entries. Overflow/native/permission/worker errors are redacted and visible in the monitor and Settings. Successful unrelated sends do not clear a delivery warning; an explicit permission check can clear it. Events are never retried or replayed automatically. Preference/selection/acknowledgement changes invalidate queued delivery; an OS request already in flight cannot be recalled. Quit discards backlog and joins the worker after its current operation. macOS waits are capped at five seconds; a permission prompt may remain open after timeout, so Check can be used later.

Windows setup registers `org.rustyjenkinstray.app` under the current user's `Software\Classes\AppUserModelId`, with this application's display name. It never borrows PowerShell or another app's identity. This registration is not an installer.

Windows in-session toast activation is implemented through a bounded, payload-free
Open signal. A live callback requests reveal of its owning running session without
refreshing Jenkins, changing pages or opening a browser. At most 32 native callback
registrations are retained; older callbacks are retired. Quit, service teardown
and unexpected worker exit suppress pending and later callbacks. Clicking an
already-delivered alert can request Open even after future delivery is disabled.
Actual Windows OS click delivery and native coverage remain unverified, so this
implementation is not yet accepted as completed platform behavior. macOS callback
integration and cross-session notification relaunch remain unfinished; the declared
macOS 11 minimum is unchanged.

Automated macOS tests exercise unbundled errors and query-only signed-bundle permission without prompting or sending banners. Native delivery is covered through injected workers and real platform call paths, but positive visible/audible delivery requires user-granted permission and is not established by those tests. Complete Windows-target source checks and strict Clippy pass using a local cross-compiler; those checks do not execute Windows code or establish native presentation, activation or coverage.

The actual controls were rendered with isolated fixture state and inspected in [this Settings capture](screenshots/desktop-alerts.png). Its granted state is injected fixture data, not evidence of native authorization.

## macOS Notification Center delivery check

Run this from a signed-in macOS desktop with local code signing available.

```sh
RJT_INTERACTIVE_MACOS_ALERT=1 cargo test --lib --locked interactive_macos_notification_delivery -- --ignored --nocapture
```

Choose **Allow** for **Rusty Jenkins Tray Delivery Probe** when macOS asks.
The test signs a temporary app with a fresh bundle identifier, submits one
silent notification, and waits for that exact request to appear among the
app's delivered notifications. It prints a scheduling receipt message and
a separate delivery result after checking that its request was removed.
The test uses no Jenkins connection, saved app settings or credential store.
macOS may retain the temporary app's entry in System Settings → Notifications.
Banner visibility, sound and click activation require their own checks. See
the [Apple documentation for delivered notifications](https://developer.apple.com/documentation/usernotifications/unusernotificationcenter/getdeliverednotifications(completionhandler:)).

To check the signed fixture identity and initial permission without requesting
authorization or sending a notification, use the separate query-only smoke.

```sh
cargo test --lib --locked signed_delivery_probe_permission_query -- --ignored --nocapture
```

## Interactive Windows toast check

Run this from a signed-in Windows desktop that permits notifications.
For a revision-bound log with the automated Windows checks, use the
acceptance runner with `-InteractiveToast`. See the
[Windows acceptance procedure](releasing.md#local-windows-acceptance).
To run the probe by itself, use the following command.

```powershell
cargo test --lib interactive_owned_toast_activation --locked -- --ignored --nocapture
```

Click the body of each silent **Rusty Jenkins Tray probe** toast as its title
appears in the terminal. Each has a 30-second click window. The live
registration must queue Open. The retired registration and the closed
activation handle must receive a native click without queuing Open. The test
uses a generated current-user notification identity and removes its
registration and owned toasts when it exits. Allow an unsuccessful check
to time out so cleanup can run.

The probe verifies in-process WinRT click delivery and the Open signal. The
separate desktop tests cover consuming that signal and requesting window
reveal. The interactive probe is opt-in and is excluded from normal Windows CI.
