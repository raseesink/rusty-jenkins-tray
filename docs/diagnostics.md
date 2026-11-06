# About and session diagnostics

Open **About** from the monitor or Settings to see the running Cargo package version, license, operating system and architecture. Back returns to the previous page. Monitoring and accepted background actions continue while About is open.

**Copy support report** requests an OS clipboard transfer. 'Copy requested' acknowledges the request; it does not guarantee that the desktop environment accepted it. Opening About alone never copies anything.

The plain-text report contains application metadata, the number of configured servers and selected jobs, and at most the latest 64 session observations, oldest first. Observations cover session start, accepted refresh requests, cancellation requests, accepted report job/error totals and cancellation state, terminal worker/tray failure and a shutdown request. Only reports matching the current monitoring revision are recorded. Automatic reports appear even without a manual refresh request.

The journal accepts fixed categories, counts and booleans. It never accepts controller/project labels, URLs, job/build identities, filesystem paths, credentials, request/response bodies or arbitrary exception text. Aggregate counts still reveal the size of a configuration; review that information before sharing it. Existing job rows remain the place to inspect individual read errors locally.

History stays in memory and resets on exit. This first diagnostic surface cannot recover startup failures or crashes, identify an exact source commit, or report build-action, credential, login-registration or notification service errors. Those services retain their existing local feedback. There is no log file, automatic upload or update check in this feature.

Opening About clears pending destructive confirmations and credential/build-option drafts; accepted worker operations continue. Hide returns to the underlying page when reopened from the tray.
