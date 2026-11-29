# Persistent desktop runtime failure review

The native window passes the first terminal worker and tray failures to a
background journal writer. The launcher keeps settings ownership while the
writer drains accepted records and then appends the terminal lifecycle
observation. Smoke launches and duplicate launches leave the journal alone.

The original regression failed when a journal ending in a runtime failure
was reopened. The review then reproduced a launch panic when a journal write
failed and its stderr pipe had closed. The warning now uses a fallible write,
preserving the application exit status. A second test queues a tray failure
as the window returns an error, covering both working and temporarily
unavailable storage. In either case the launch result is preserved, and a
subsequent successful write retains the pending observation before `failed`.

The strict coverage summary exposed two uncovered lines in the desktop
library instantiation even though the merged source view showed both failure
paths exercised. The recorder now handles its disabled state internally.
Desktop failure handlers submit the same fixed observations in every session,
and only admitted normal launches can have an active journal writer.

On arm64 macOS, formatting, strict Clippy and all 664 test executions passed,
including native foreground, background, duplicate-launch and signed-bundle
smoke. The strict report covers all 10,939 lines, 1,166 functions and 16,700
regions. The Windows LLVM check and strict Clippy passed and linked the app
and all 66 test executables. Windows runtime and coverage require the native
acceptance run.
