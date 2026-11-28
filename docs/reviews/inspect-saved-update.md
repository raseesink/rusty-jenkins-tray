# Saved update package inspection review

About passes the captured release and path to the existing offline package
inspector through the download service's owned worker slot. The worker reopens
only a regular file and validates a private copy against the signed metadata.
The result describes that inspection time. A later installation would require
its own publisher and file verification.

The review exercises an edited destination, a cleared offer and a newer signed
offer while retaining the original version and path. It also covers replaced
bytes, expired metadata, a missing file, a directory, and macOS symlink and
FIFO substitution. Startup refusal and worker panic preserve the archive and
show fixed feedback. Keyboard, navigation, retry and shutdown tests verify
that accepted work stays owned and Quit waits for it to finish.

The Windows GNU source and strict Clippy checks include a Windows-only
sharing-denial regression. Native execution of that regression remains open.
Formatting and strict macOS Clippy passed. The macOS gate passed 627 test
executions, including native smoke, and covered all 10,409 lines,
1,107 functions and 15,758 regions.
