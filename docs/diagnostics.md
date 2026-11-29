# About and session diagnostics

Open **About** from the monitor or Settings to see the running Cargo package version, license, operating system and architecture. Back returns to the previous page. Monitoring and accepted background actions continue while About is open.

**Copy support report** requests an OS clipboard transfer. 'Copy requested' acknowledges the request; it does not guarantee that the desktop environment accepted it. Opening About alone never copies anything.

The plain-text report contains application metadata, the number of configured servers and selected jobs, and at most the latest 64 session observations, oldest first. Observations cover session start, accepted refresh requests, cancellation requests, accepted report job/error totals and cancellation state, terminal worker/tray failure and a shutdown request. Only reports matching the current monitoring revision are recorded. Automatic reports appear even without a manual refresh request.

The journal accepts fixed categories, counts and booleans. It never accepts controller/project labels, URLs, job/build identities, filesystem paths, credentials, request/response bodies or arbitrary exception text. Aggregate counts still reveal the size of a configuration; review that information before sharing it. Existing job rows remain the place to inspect individual read errors locally.

The clipboard report stays in memory and resets on exit. It does not include the separate persistent lifecycle journal described below, an exact source commit, or build-action, credential, login-registration or notification service errors. Those services retain their existing local feedback. Nothing is uploaded automatically.

Opening About clears pending destructive confirmations and credential/build-option drafts; accepted worker operations continue. Hide returns to the underlying page when reopened from the tray.

## Persistent startup diagnostics

After acquiring exclusive settings ownership, normal launches write a sidecar beside the **resolved settings file**, appending `.startup-journal` to its filename. For example, `settings.json` uses `settings.json.startup-journal` in the same directory. This follows the standard OS configuration location described in [desktop instructions](desktop.md), or the `--config` override, including its resolved symlink target. Smoke runs and duplicate launches never write it. Settings filenames ending in `.startup-journal` (case-insensitive, after resolving aliases) are reserved and rejected before settings access.

The file contains fixed newline-delimited categories for `startup`, `ready`
(services prepared), `completed` (the native window returned successfully),
`failed` (preparation or the native window returned an error), `worker failed`,
`tray failed`, `previous session incomplete`, and `history reset`. It contains
no dates, machine or user names, addresses, settings values, paths, credentials,
or exception text. Atomic replacement retains at most the latest 64 records.
The reader takes at most 4097 bytes. More than 4096 bytes, invalid UTF-8,
unknown records, a missing final newline, or more than 64 records resets
history. Nonregular destinations, including symlinks, are rejected.

When the desktop sees a terminal worker or tray failure, it sends one record
per category to a background writer. Accepted records drain before the final
session observation. A journal ending in `startup`, `ready`, `worker failed`,
or `tray failed` yields `previous session incomplete` on the next launch.
A crash, forced termination, power loss, or failed final write can leave that
history. The record identifies the missing terminal observation. Argument,
bundle, and ownership errors before admission, panic stacks, and individual
Jenkins read errors stay outside this history.

Journal failures try to emit the fixed message `Startup diagnostics unavailable;
monitoring can continue.` on stderr. The desktop launch result is independent
of journal and stderr availability. Storage can delay startup or the final
drain after the window exits, and forced termination can lose queued records.
To clear the local evidence, quit the app and delete the sidecar. The next
admitted launch creates a fresh one. The app never uploads the sidecar. Review
the file before sharing it manually.
