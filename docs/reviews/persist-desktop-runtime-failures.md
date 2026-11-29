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
