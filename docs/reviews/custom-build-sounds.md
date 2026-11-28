# Custom build sounds

The first tests failed because the sound choices and batch selection API
were missing. The implementation stores four version-two WAV choices,
restores them after restart, and queues one configured sound for an accepted
batch through the existing playback worker. Sound-only delivery avoids the
banner permission path. When a batch uses a WAV, its banners are silent.

Review separated sound and banner errors so a permission denial cannot hide
a playback failure. A preference import that replaces the saved WAV choices
clears the old editor draft. Tests cover import preview and replacement at
minimum window size, invalid saved paths, redacted playback errors, stale
worker epochs and system sound fallback. A generated silent WAV exercises
the native adapter without requiring desktop notification permission.

The final macOS coverage gate passed 611 executions, including native sound,
window and tray fixtures, with 100% of 10,071 production lines, 1,065
functions and 15,270 regions covered. Formatting, strict Clippy and
Windows GNU source and Clippy checks passed. Native Windows audio remains
unverified for this revision.
