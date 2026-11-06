# About and session diagnostics

Open **About** from the monitor or Settings to see the running Cargo package version, license, operating system and architecture. Back returns to the previous page. Monitoring and accepted background actions continue while About is open.

**Copy support report** requests an OS clipboard transfer. 'Copy requested' acknowledges the request; it does not guarantee that the desktop environment accepted it. Opening About alone never copies anything.

The plain-text report contains application metadata, the number of configured servers and selected jobs, and at most the latest 64 session observations, oldest first. Observations cover session start, accepted refresh requests, cancellation requests, accepted report job/error totals and cancellation state, terminal worker/tray failure and a shutdown request. Only reports matching the current monitoring revision are recorded. Automatic reports appear even without a manual refresh request.

The journal accepts fixed categories, counts and booleans. It never accepts controller/project labels, URLs, job/build identities, filesystem paths, credentials, request/response bodies or arbitrary exception text. Aggregate counts still reveal the size of a configuration; review that information before sharing it. Existing job rows remain the place to inspect individual read errors locally.

The clipboard report stays in memory and resets on exit. It does not include the separate persistent lifecycle journal described below, an exact source commit, or build-action, credential, login-registration or notification service errors. Those services retain their existing local feedback. Nothing is uploaded automatically.

Opening About clears pending destructive confirmations and credential/build-option drafts; accepted worker operations continue. Hide returns to the underlying page when reopened from the tray.

## Persistent startup diagnostics

After acquiring exclusive settings ownership, normal launches write a sidecar beside the **resolved settings file**, appending `.startup-journal` to its filename. For example, `settings.json` uses `settings.json.startup-journal` in the same directory. This follows the standard OS configuration location described in [desktop instructions](desktop.md), or the `--config` override, including its resolved symlink target. Smoke runs and duplicate launches never write it. Settings filenames ending in `.startup-journal` (case-insensitive, after resolving aliases) are reserved and rejected before settings access.

The file contains only fixed newline-delimited categories: `startup`, `ready` (services prepared), `completed` (native window execution returned successfully), `failed` (preparation or window execution returned an error), `previous session incomplete`, and `history reset`. It contains no dates, timestamps, machine/user names, addresses, settings values, paths, credentials or exception text. At most the latest 64 records are retained in order, replaced atomically. Only 4097 bytes of old history are read; content exceeding 4096 bytes, invalid UTF-8, unknown records, missing final newline or more than 64 records resets history to the fixed reset observation. Nonregular destinations, including symlinks, are rejected.

A previous final `startup` or `ready` observation yields `previous session incomplete` on the next launch. This can follow a crash, forced termination, power loss or a failed final journal write; it does **not** establish a crash or its cause. Recording is best effort and cannot guarantee evidence after a disk or power failure. Argument/bundle/ownership errors before session admission, panic stacks and individual service errors are not retained. `ready` does not prove that the OS displayed a window, tray icon or notification.

Read/write failures emit only `Startup diagnostics unavailable; monitoring can continue.` on stderr and do not alter the desktop launch result. Local filesystem operations can still delay startup or shutdown if storage stalls. The journal is local support evidence, not a tamper-proof audit log. To clear it, quit the application and delete the sidecar; the next admitted launch creates a fresh one. It is not automatically copied or uploaded; review it before sharing it manually.
