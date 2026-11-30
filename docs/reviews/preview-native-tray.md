# Native tray preview review

The preview runs the normal native icon adapter and elapsed-time animation
against a fixture building job. It bypasses live services and settings
ownership, so it can run beside an ordinary monitoring session.

The first CLI tests failed because the preview argument was rejected.
Passing tests cover incompatible arguments, missing bundle identity,
preserved settings bytes, normal-session ownership and absent captures.
The desktop harness advances the hidden preview clock, observes a changed
frame, and exercises reveal and cooperative Quit.

Review found that an ordinary and a preview tray menu would show the same
Open and Quit labels. The preview menu now names both actions explicitly
and retains the existing action IDs.

The extracted Windows development ZIP passed native smoke. A separate
packaged preview started hidden and remained active beyond the smoke
deadline without creating captures. The harness stopped the owned preview
process after the launch check. Cooperative Quit was verified in the desktop
harness.

The first coverage run exposed a credential-worker test race. Its update
sender could disconnect before the command receiver finished unwinding.
The test now waits for thread termination before checking that the
disconnected command channel rejects new requests.

The Windows gate passed formatting, strict Clippy, the full automated suite
and the native tray, startup dialog, credential and WAV fixtures. LLVM
reported 100% of 11,630 production lines, 1,245 functions and 17,717 regions.
Live macOS menu-bar appearance and coverage of this revision still need a Mac.
