# Desktop shell

The interface embeds Source Sans 3 Regular and Semibold, with 16-point body text,
14-point secondary text and heavier buttons/headings. No OS font installation or
runtime download is needed. Existing symbol and monospace fallbacks are retained;
this does not promise coverage of every writing system. About includes the bundled
font copyright and SIL Open Font License notice. Font provenance and digests are
recorded in `assets/fonts/source-sans-3/README.md`.

Detailed and Compact show the raw job result and build activity in a tinted
badge. Hover over the badge for build details. Table lists the raw result and
building, stuck and stale states in the Status column. Acknowledging a project
changes its contribution to the tray while the monitor continues to show the
Jenkins result. See the card layout fixture captures in
[light](screenshots/monitor-status-badges-light.png) and
[dark](screenshots/monitor-status-badges-dark.png).

Run from this repository with the pinned Rust toolchain:

```sh
cargo run --locked
cargo run --locked -- --config /path/to/settings.json
cargo run --locked -- --background
```

Ordinary startup opens `RustyJenkinsTray/settings.json` beneath the OS configuration directory: `~/Library/Application Support` on macOS and roaming app data on Windows. `--config PATH` chooses a different file for both loading and saving. A missing file starts empty without writing until the first accepted settings edit. Malformed or unsupported files fail without replacement.

The Windows desktop executable uses the GUI subsystem, so Windows can open
the tray app without an extra console. A launch failure shows a fixed
native error dialog when the process has no stderr. Scripted launches can
capture the same diagnostic by redirecting stderr and checking the exit
status.

Use Settings to add a server, edit its label/URL or remove it after confirmation. Draft changes do not affect monitoring until Save succeeds; Cancel restores the committed fields. Blank names, invalid/credential-bearing URLs and duplicate normalized endpoints are rejected. Existing relative project selections survive label/endpoint edits; removed/relocated rows leave the tray immediately, and accepted changes request a new polling revision. A failed worker refresh after a save does not undo the saved settings.

Native credentials are resolved only on background workers for saved controllers. Endpoint changes never transfer credentials, and removal currently retains any secure-store entry. Select a saved server to discover projects in the background. Reload projects starts a fresh discovery; Cancel discovery discards its outstanding result. Search full hierarchical names, toggle individual choices, select/deselect visible rows, or clear every choice for that server. Each accepted choice saves before monitoring receives a fresh revision. A failed save retains prior choices. Selected jobs absent from discovery remain visible with a saved/unavailable marker, and can be unchecked explicitly. Discovery never replaces the saved selection.

Discovery uses the saved controller identity, not an unsaved URL draft. It shares native-vault identity with polling and never silently becomes anonymous on a vault error. Work is serialized, bounded to 10,000 resources and ten seconds per HTTP read, and cancelled between reads after server switches/reloads or Quit. The event loop waits responsively for polling, discovery and credential work before joining. Use Authentication to enter a username and masked API token, then Save credentials; presence reads never prefill secret values. Forget credentials requires confirmation. Successful changes refresh discovery and monitoring. Drafts clear when leaving/hiding Settings, changing controllers or submitting. Accepted writes finish before Quit; backend failures remain explicit. The [project picker preview](screenshots/project-picker.png) shows the actual Settings page rendered with fixture data; the [configuration schema](configuration.md) remains compatible.

Settings also offers immediate-save build-activity filters. Accepted events appear in Recent activity, with at most 100 retained for this session. Clearing activity does not replay previously observed builds. These controls record in-app activity; native alerts and sounds remain pending.

The window groups jobs by controller by default, searches hierarchical names without case sensitivity, and offers light and dark themes. Detailed and Compact show the raw status, build number and stale errors. Refresh supersedes the accepted worker revision so obsolete results cannot replace current state. Cancel remains cooperative between reads.

Select a controller heading with the mouse or keyboard to collapse or expand
its jobs in any grouped layout. Monitoring and accepted build actions continue.
Search shows matching rows regardless of disclosure, and clearing the search
restores the session's group choices.

Enable **Problems only** beside search to show failed, unstable, indeterminate,
stale, or currently stuck jobs in any layout. Acknowledged failures remain
visible. Search further narrows the list by name. The match count includes every
job that passes the filters, including jobs in collapsed groups. Clearing both
controls restores the previous controller disclosure. The filter starts off each
session and background monitoring continues for every selected job.
[Light preview](screenshots/monitor-problems-light.png) ·
[Dark preview](screenshots/monitor-problems-dark.png).

Select **Compact** beside search to scan more jobs at once. Select a
job's title with the mouse or keyboard to show its actions and build details.
Selecting another title closes the previous job. Build requests and their
feedback continue when the controls are closed. The layout is saved per settings
file and restored on launch. If a save fails, the current layout stays active and
you can retry the selection. [Light preview](screenshots/compact-monitor-light.png) ·
[Dark preview](screenshots/compact-monitor-dark.png).

Select **Table** to compare jobs and their last build, success and failure dates
in UTC. Use the mouse or keyboard to activate a column header and activate it again
to reverse the arrow and sort order. Equal values keep their usual order. Missing
dates appear last in either direction. Use **All controllers** to sort across
controllers. Press Up or Down to move between job titles and Enter to open details.
The headers stay visible as you scroll. [Table fixture and benchmarks](reviews/dense-monitor-performance.md).

In Detailed and Compact, use **Sort jobs** to order each controller's visible jobs by latest build,
success, or failure. Dated jobs appear newest first, followed by jobs without
a usable date. Ties keep the default URL order. Compact rows show the chosen
UTC date. Sorting lasts for the current session and uses the observed report,
including dates from saved snapshots marked stale. [Light preview](screenshots/monitor-sort-light.png) ·
[Dark preview](screenshots/monitor-sort-dark.png).

**Last check** beside search shows when the worker completed the latest accepted
batch with monitored jobs. The time is in UTC. Read errors still count as
attempts and remain visible on the affected jobs. Cancelled, obsolete and empty
batches leave the previous time in place, and the label starts empty each session.

Closing hides the window to its native tray. Left-click or the Open Jenkins menu item shows and focuses it. The menu also offers Display build status, Settings, About, Hide window, Refresh and Quit. Settings is disabled in hosts without a settings store. Page navigation clears unsent confirmations and sensitive drafts while accepted work continues. Active or uncertain import commits take precedence and remain visible in Settings.

**Display build status** opens a read-only view of observed jobs grouped by
their effective tray health. Rows show the controller and project path and mark
building, stuck or stale jobs. Failed and unstable jobs show any Jenkins-reported
culprits for their last failed build. **Back** returns to the previous page and
preserves the monitor search and filters. Build status, Settings and About open
in the existing session without refreshing Jenkins.

On macOS and Windows, a smooth-edged badge shows build health. During a build,
a highlight sweeps around the surrounding ring in a two-second loop, including
while the window is hidden. The ring identifies a running build even when the
shell displays a single frame. A small amber badge indicates a stuck job.
A tray update failure brings the window back and disables hiding. Closing
without a healthy tray quits.

Right-click a job title for its actions in any monitor layout. With a job
title focused, press the Menu key or Shift+F10, use the arrows to choose an
action, and press Enter. Escape closes the menu and returns focus to the title.
The same confirmations apply to build actions from either surface.

Use **Manage projects** beside a controller heading to open its project picker
with search focused. This works with collapsed groups and with groups shown by
job filters. Controllers without monitored jobs offer **Choose projects**.

Hover over the tray icon for aggregate health and up to two jobs that need
attention. The tooltip gives their monitored paths and a count of additional
jobs. It follows the same acknowledgement policy as the tray icon.

`--background` starts with the window hidden and the native tray operating. Open Jenkins shows/focuses the same monitoring session. A tray creation failure terminates startup; a later tray failure brings the hidden window forward. Configuration and optional bundle-identity requirements still apply. This flag does not register the application to start at login.

Settings now offers explicit [Start at login controls](startup.md). Check inspects the per-user OS entry; Enable/Disable and confirmed replacement operate in the background using this session's captured executable and settings path. Opening the app never registers it automatically. Unbundled macOS executables show an unavailable explanation; smoke/previews never change real startup locations.

Ordinary launches acquire exclusive ownership of their resolved settings target before reading settings, accessing the vault or starting services. A duplicate interactive launch queues an Open request for that same session and exits without starting another monitor. A duplicate `--background` launch exits successfully without requesting reveal. Distinct `--config` targets remain independent.

The owner consumes an empty `<settings filename>.instance.open` marker and uses its normal Open action to reveal/focus the same page. Repeated requests coalesce; a queued request can survive an owner exit and reveal the next session for that same settings target. Submission success means the request was queued, not proof of physical OS focus. Quit never reopens for a pending request. Conflicting nonempty files, directories or symlinks are rejected without overwriting their contents/targets. A mailbox failure is reported once while the normal tray and monitoring remain available. The `.instance.open` suffix is reserved for this protocol and cannot name a settings file. No project URL, credential or executable payload is accepted.

The OS file lock lives in `<settings filename>.instance.lock` beside the resolved file. Its empty or existing contents are not a PID or running-state marker. The artifact remains after exit; do not remove it to bypass a running owner. Normal guard release explicitly unlocks; the OS also releases ownership on abrupt process exit. Relative paths and existing symlink aliases resolve once to the same settings target; settings I/O uses that resolved path for the session. Lock/storage failures remain explicit and never permit an unlocked start. Lock artifacts that are symlinks or nonregular files are rejected without modifying their targets. Resolved settings filenames ending in `.instance.lock` (ignoring ASCII case) are reserved, so another cooperating settings writer cannot replace a live lock artifact. Required bundle identity is validated before any ownership artifact or duplicate exit. Arbitrary external writers, hostile path replacement, hard-link aliases and filesystems without working locking semantics are outside the cooperating-process guarantee.

Quit requests worker stop and keeps the event loop running until the current operation finishes, then joins and closes. The configured HTTP deadline is ten seconds; native credential authorization follows OS behavior. A signed [macOS development bundle](packaging.md) is available. Native notifications/sounds and release packaging remain roadmap work.

## Native smoke and coverage

To inspect the real tray animation with fixture jobs on either desktop, run:

```sh
cargo run --locked -- --preview-tray --background
```

On macOS, look for the icon in the menu bar. On Windows, look in the
notification area and its overflow menu. The build-health symbol should stay
steady as the highlight sweeps around the running ring. Use **Open Tray
Preview** to reveal the fixture monitor, **Display build status** to see its
grouped jobs, or **Quit Tray Preview** to end the session. Omit `--background`
to open the window at startup. A built executable,
including the executable inside a macOS app bundle, accepts the same arguments.
Preview runs entirely on in-memory fixture jobs, independent of your Jenkins
settings and connections.

To check the ad-hoc signed macOS app with its runtime identity required,
launch its executable from a disposable directory:

```sh
cargo build --locked --bin rusty-jenkins-tray --bin bundle-app
preview_dir=$(mktemp -d)
target/debug/bundle-app target/debug/rusty-jenkins-tray "$preview_dir/Rusty Jenkins Tray.app"
(cd "$preview_dir" && "./Rusty Jenkins Tray.app/Contents/MacOS/rusty-jenkins-tray" \
  --preview-tray --background --require-bundle)
```

Check that the preview window starts hidden and the menu-bar highlight keeps
sweeping. Right-click the icon and select **Open Tray Preview**. Use **Hide
window** and confirm the animation continues, then select **Quit Tray Preview**
and confirm the status item disappears and the process exits successfully.

```sh
cargo run --locked -- --smoke
```

Smoke mode uses in-memory fixture jobs and never reads user settings or credentials. It creates a real window and tray, refreshes, captures the app's light and dark window, hides and reopens it, then quits. It requires all sixteen animation frames to reach the native tray adapter while hidden, an accepted report, both captures, hidden and reopened states, and clean worker shutdown. Missing evidence fails the command. Images default to `target/desktop-smoke-light.png` and `target/desktop-smoke-dark.png`. Use `--smoke-output DIR` with `--smoke` to choose another directory. The app creates it before opening the window. `--require-bundle` additionally requires the expected macOS runtime app identity.

`--smoke --background` additionally proves the fixture session starts hidden, then opens for the first capture and completes the same tray lifecycle. Smoke skips real instance ownership as well as user configuration/credential access. The coverage gate explicitly runs both foreground and background native smoke tests; their output files are isolated for the background test.

Combine native and headless execution for the full project coverage gate:

```sh
bash scripts/coverage.sh
```

The script cleans old profiles, runs all default tests (including expected CLI failure), explicitly runs the ignored native smoke tests against the instrumented executables, then enforces 100% line/function/region coverage. The signed macOS smoke also uses Apple's Swift compiler for a WindowServer probe of the background preview's visibility. Using the test-built executable keeps one dependency-feature graph for UI tests and native runtime coverage. There are no project-source exclusions. Native startup, adapter setters, executable and event loop are included. Native smoke is additional runtime evidence and does not establish every OS event or branch. Windows runtime verification must be recorded separately from macOS results.

## Framework decision

The monitor's **Dark theme** checkbox saves an explicit light/dark choice and
restores it on restart. A failed settings write keeps the previous theme and
shows a retryable error. Older settings start in light mode, and importing legacy
settings preserves the local theme. Fixture/library sessions without a settings
store keep the choice only for that session.

eframe/egui 0.37 provides Rust widgets, AccessKit and an explicit hidden-window logic callback. tray-icon 0.26 supplies native status items/menus. macOS retains Glow. Windows selects Wgpu to avoid requiring a modern OpenGL driver. Hosted Windows native smokes and extracted-package verification passed. The isolated opt-in renderer probe uses the same platform policy as the application. Wgpu dependencies are enabled only for Windows. egui_kittest exercises the actual widget/accessibility tree without opening native windows. See the [App contract](https://docs.rs/eframe/0.37.0/eframe/trait.App.html) and [tray threading requirements](https://docs.rs/tray-icon/0.26.1/tray_icon/).

## Browser actions

Each monitored job offers **Open project** and **Open console**. Console navigation uses the displayed last build number, including when the snapshot is stale, and is disabled until a build is known. In the detailed view, double-click the job title to open the console for failed, unstable or running jobs. Other jobs open their project page. Acknowledgement preserves the same shortcut.

Buttons support keyboard activation. Navigation preserves controller context and encoded job directories and ignores URLs supplied in build payloads. Invalid destinations disable the actions. Browser requests use the system default browser through eframe on macOS and Windows; a request does not verify that the external browser opened or loaded Jenkins. Browser authentication uses its own session.

## Run a build

Use **Run build** on an ordinary monitored job to submit its standard Jenkins build action. Submission resolves current controller credentials on a background thread. Only one submission can be in progress, and the interface stays responsive while Quit waits for it to finish. Accepted requests show **Build queued.** and refresh monitoring. Later observations report when a build starts or completes. Results remain attached to the original job/controller even if selection changes.

A failed or unknown result asks you to check Jenkins before trying again. The application never automatically repeats a build POST after a lost response, refresh, hide or settings edit. Cancel refresh only cancels monitoring reads.

For a recognized parameterized job, choose **Build with parameters…** on the
job card or in its context menu. The default browser opens the Jenkins form
for that job. Enter values and submit in Jenkins using your browser's session.
The action is unavailable when the observation is stale or Jenkins reports
that the job is unbuildable.

## Desktop alerts

Settings offers separate opt-in alert/sound preferences and Check/Allow/Test controls. Only Allow requests permission or registers the Windows identity; normal startup and polling never prompt. macOS native alerts require the signed development `.app`, while unbundled monitoring remains available. Alerts use existing activity filters/acknowledgements and continue while the window is hidden. See [delivery behavior and verification limits](notifications.md#native-desktop-alerts).

## Build details

Each job shows last-success and last-failure references with UTC scheduling timestamps. **Build details** expands with mouse or keyboard to show the observed build result or running state, scheduling timestamp, reported duration, estimate, description, and causes. It identifies Jenkins-reported culprits for the latest build and groups any names for the last success and last failure under their own build numbers. Hover raw status for the bounded latest-build details. Expansion uses the accepted snapshot and stays independent per job. Acknowledgement preserves the raw values.

**Build details** also shows the full Jenkins project address used by **Open
project**. Use **Copy project address** to copy it, including the controller
context and any encoded folder or branch names. This works in all layouts
and remains available when the build observation is missing or stale.

The status row shows estimated time remaining or time over the estimate for an
observed running build with usable timing. The estimate reflects the last check
and updates with polling. Stale, cancelled and completed reports leave the
card without a running estimate. Run build is unavailable while an abort or
queue cancellation confirmation is open.

Missing data says Not available; a retained snapshot after a read error has a saved-snapshot warning. Negative/out-of-range estimates are unavailable, and nonpositive estimates are not shown as predictions. Durations show reported milliseconds/whole seconds rather than extrapolated progress. Text is literal, not HTML. Descriptions are limited to 2000 Unicode characters; each cause/name to 256 characters and each distinct list to ten entries, with omission indicators. Culprits reflect Jenkins metadata and do not establish responsibility.

Inspected actual fixture-window captures: [light](screenshots/build-details-light.png), [dark](screenshots/build-details-dark.png). They use local fixture data only.

Use **Stop monitoring** on a job card to save its deselection and immediately remove its row and tray contribution. This affects local monitoring only: Jenkins jobs, builds and credentials remain unchanged, and accepted build submissions finish. Re-select the job in Settings to monitor it again; recent activity remains available. Save failures keep the card and display an error for retry. If the subsequent refresh fails, the saved removal remains effective with a worker error. The [monitor preview](screenshots/monitor-removal.png) shows the action in an actual fixture window.

## Refresh interval

Settings offers **Refresh interval (seconds)** and **Save refresh interval**. Choose a whole number from 1 to 1000000; the default is 15. The delay starts after each refresh finishes, so slow batches never overlap. A successful changed value saves before an immediate refresh, then controls later automatic waits. Invalid values or save failures keep the committed schedule and retain the draft for retry. An unchanged save does no write or refresh. See the [actual Settings preview](screenshots/refresh-interval.png).

## Project build token and cause

Each monitored card offers **Build options** when the native options service is available. Enter a masked **Job build token**, a **Build cause**, or both. **Save build options** replaces both saved fields; blanks omit a value and saved values are never prefilled. Use **Forget build options** and confirm to delete only this job's options. Save/Forget do not start a build or refresh monitoring. Close, Hide, Settings navigation and monitoring removal discard the draft; accepted vault changes still finish.

Options belong to the normalized saved controller and exact relative job directory, including path case and encoded branch names. They live in a separate native-vault namespace, never configuration JSON. Stopping monitoring or changing a controller address does not copy/delete options; use Forget at the original address before removing it if needed. Controller username/API-token credentials remain independent.

Run build loads current options once on its background thread and includes nonempty token/cause as encoded POST form fields, with the existing controller authentication and anonymous crumb/cookie rules. A job token does not provide the API-token CSRF exemption. Vault errors prevent submission; lost POST responses remain uncertain and are never retried automatically. A pending options mutation blocks new build/target changes, and Quit waits responsively for accepted storage and build work.

At least one value must be non-whitespace, control characters are rejected, and the combined UTF-8 limit is 1024 bytes to fit native credential storage. Owned payloads/drafts zeroize and diagnostics redact their values; OS, UI and HTTP libraries can make internal copies outside that control. See the [native fixture-window editor](screenshots/project-build-options.png). Windows runtime and live-controller verification remain outstanding.

## Abort an observed running build

Use **Abort build** on a monitored card, review the exact job/controller and build number, then activate **Confirm abort**. The action requires the latest accepted report to contain a positive last-build number with `building: true`, without a read error, cancelled batch or failed monitoring service. Animated status color or acknowledgement alone cannot enable it. If that observation changes before confirmation, the prompt retains its original number and disables Confirm; cancel and select the current build deliberately.

The application sends one POST to the captured numbered build's `/stop` endpoint. It never substitutes `lastBuild`, cancels queued work or escalates to `/term` or `/kill`. Controller authentication applies; saved project build token/cause options are for Run build and are not sent for abort. Anonymous access retains crumb/session preparation and still requires Jenkins permissions.

Run build and abort share one background action slot, and pending build-option saves also block admission. Closing/cancelling the prompt, hiding the app, Settings navigation, deselection or Quit discard an undispatched confirmation. Once dispatched, the target and operation number are retained through selection changes and responsive Quit. Cancel refresh affects monitoring only.

Accepted requests show **Abort request accepted for build #N. Check Jenkins for completion.** and request fresh monitoring. The message does not claim final aborted state; interruption is asynchronous. HTTP 200/202/204 acknowledge the request; a 302/303 only acknowledges when its single Location header resolves exactly to the job or captured build directory, without following it. Other responses remain explicit redacted failures; a lost POST response is uncertain and never automatically retried. See [Jenkins abort behavior](https://www.jenkins.io/doc/book/using/aborting-a-build/) and the [actual fixture confirmation](screenshots/build-abort-confirmation.png). Live Jenkins and Windows runtime validation remain outstanding.

## Cancel an observed queued build

Detailed and Compact rows and Table job details show **Queued** for a current
queue item, even if a build is running or the queue ID is unavailable. The Table
Status column also shows **Stuck** when Jenkins reports it. Queue details include
the reported queue entry time
in UTC and any readable Jenkins reason as bounded plain text. The monitor
hides queue cues when the observation is stale, cancelled or retained after
a worker failure.

Use **Cancel queued build**, review the exact job/controller and queue ID, then activate **Confirm cancellation**. **Keep queued** or the prompt's close button dismisses it without a request. Queue cancellation requires a healthy monitor, a selected job in the latest accepted non-cancelled report, no read error and an explicit ID from 1 through 9223372036854775807. A job can have a running build and another queued item; cancellation only addresses that queue ID and never stops the running build. Stuck state, status color and acknowledgement do not determine eligibility.

If the current observation changes or disappears, the prompt keeps the captured ID and disables Confirm. Cancel and choose the current item deliberately. Opening abort or queue cancellation replaces the other prompt. Hide, Settings navigation, deselection and Quit discard undispatched confirmation. Long identities scroll so controls remain reachable.

Run, abort and queue cancellation share one background action slot; pending build-option writes also block admission. Dispatched cancellation retains its original controller/job/ID through later selection changes and responsive Quit. It uses controller credentials and anonymous crumb/session preparation, without loading project build options. No monitoring cancellation, refresh or settings change automatically repeats the POST.

HTTP 204 shows **Cancellation request accepted for queue item #N. Check Jenkins for completion.** and requests a fresh monitoring revision. Raw queue/build observations remain unchanged until a new report. HTTP 404 explains that the captured item is no longer available or readable; it does not prove cancellation. Other failures and unknown outcomes advise checking Jenkins before retrying. See the [native fixture confirmation](screenshots/queue-cancellation-confirmation.png) and [client contract](jenkins-client.md#queue-cancellation). Live Jenkins effects and Windows runtime remain unverified.

## Clipboard paste

Server name and Server URL use the system clipboard through eframe's native clipboard integration. Use Command+V on macOS or Ctrl+V on Windows while the field is focused. Pasting edits the draft; **Save server** is still required. Rebuild or restart through `cargo run --locked` after pulling the clipboard fix; an already-running older executable retains its internal-only clipboard fallback.

Portable tests exercise paste events in both server fields and verify that the normal application dependency graph includes the native clipboard backend. On macOS, run `osascript scripts/test-macos-clipboard.applescript "$PWD"` from this checkout to test externally copied fixture text through the actual native adapter into the URL widget. The wrapper saves and restores the full clipboard record on success and test failure; no original clipboard contents are printed. It uses the isolated `.toolchain` installation documented in README. This adapter test does not synthesize a physical Command+V keypress in the running window. Windows native clipboard execution still requires a Windows host.

## Saved servers after restart

**Save server** persists the server name and address before the desktop accepts the edit. It does not select projects automatically. Saved servers with no selected projects appear on the monitor as **Saved server · no projects selected**, with their name and address, even before a refresh or while a job search is active. Open Settings, choose that server and select projects to begin monitoring.

A normal `cargo run --locked` uses the standard OS configuration location, regardless of the repository's working directory. A `--config PATH` override uses that target instead; restarting with a different target opens a different configuration. Relative overrides are relative to the launch working directory, so use an absolute override if you change directories between runs. Smoke mode uses temporary in-memory fixture configuration and does not save real settings. See [configuration](configuration.md) for the file format.

The save/restart regression drives the production desktop widgets, quits, and reopens settings in separate processes using isolated default/explicit configuration targets and changed working directories. It verifies persistence and visibility in Settings without changing user files. It does not automate physical input into a running `cargo run` window; that native input path remains outside this headless regression.

## Compact desktop appearance

The monitor places its title and health together, with no tagline row. Warm stone light surfaces and slate dark surfaces distinguish job cards from the page. Rounded outlined controls retain their labels; Refresh uses a teal primary fill and an explicit keyboard focus ring. Search and toolbar controls wrap at narrower widths. Status remains text as well as color. Error text uses the selected theme palette across monitor and settings pages.

Actual native macOS fixture captures: [light](screenshots/desktop-light.png) and [dark](screenshots/desktop-dark.png). These verify macOS presentation; Windows native appearance remains to be checked on a Windows host.

## Automatic update checks

In Settings, **Automatically check for updates** controls startup/hourly release checks and saves immediately. Turning it off keeps manual checks available and lets an accepted check finish. Save failures retain the previous policy. About shows the selected policy independently of the publisher configuration. See [update checks](updates.md#automatic-check-preference).

## Friendly project names

Settings → Presentation → Use Jenkins project display names enables Jenkins'
optional job `displayName`. It defaults off. With a distinct valid alias, the job
card keeps its folder context and shows the raw project path below the title.
Search always matches the raw path and also matches friendly titles when enabled.
Absent, blank, control-bearing or overly long aliases fall back to raw names.

This preference changes presentation immediately using accepted metadata. It does
not refresh Jenkins, rename projects, change selections/credential identities,
clear acknowledgements/activity, invalidate alerts or redirect job/build actions.
Notifications/activity retain their raw configured names. Stale snapshots retain
their alias with the existing stale indicator; a newer snapshot without one falls
back to raw. Legacy JSON import can apply the flag through its explicit preference
replacement choice; stored legacy project display-name text is ignored in favor
of live snapshot metadata.

## Monitor keyboard shortcuts

On the visible monitor, press **F5** or **Command+R** (macOS) / **Ctrl+R**
(Windows) to refresh. **Command+F** / **Ctrl+F** focuses Search jobs without
changing its query. **Escape** clears a focused search and releases focus.
Hover Refresh or Search jobs for shortcut hints. Held keys do not repeat these
commands. Settings, About, job dialogs, hidden/unfocused windows and shutdown
retain keyboard ownership; same-frame navigation takes precedence.

## Optional status window icon

Settings → Presentation offers **Show build status in window icon**, saved
immediately and disabled by default for existing Rust settings. It mirrors the
tray's acknowledgement-aware health and activity frames in the native window
icon. Disabling it restores the platform default. The tray keeps its normal
status behavior independently; an icon preference change does not refresh Jenkins,
clear activity/acknowledgements or cancel queued alerts. A failed save retains the
old setting and shows a nearby error.

Native presentation depends on the OS. Windows can display window/taskbar icons;
the installed winit macOS backend ignores native window-icon updates, so this
control does not change the Dock icon. Local macOS smoke verifies lifecycle and
acceptance of commands, not visible Windows taskbar pixels. Actual Windows visual
verification of this feature remains open.
