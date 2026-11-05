## Why

Users can see a failing build but cannot navigate from the monitor to Jenkins to investigate it. Project and console navigation are core actions in the original Jenkins Tray.

## What Changes

- Add accessible Open project and Open console buttons to each monitored job.
- Add a double-click shortcut on the job title: console for failed/unstable or building jobs with a known last build, project otherwise.
- Derive browser destinations from validated controller/job identity and build number, preserving folder encoding and controller context without using server-supplied build URLs or credentials.
- Send navigation through the desktop framework's cross-platform default-browser integration.

## Capabilities

### New Capabilities

- `job-browser-actions`: Validated project/console destinations and monitor navigation gestures.

### Modified Capabilities

None.

## Impact

Desktop job cards, a pure navigation policy module, widget/policy tests, and desktop documentation. No Jenkins writes, new credentials, or new direct dependencies; enabling framework links adds its webbrowser dependency. macOS and Windows use eframe's existing browser integration; external browser launch success is outside the application's observable contract.
