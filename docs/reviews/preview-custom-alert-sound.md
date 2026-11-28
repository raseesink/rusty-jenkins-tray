# Local WAV preview

The Settings regression first failed because the preview control was
missing. It now verifies that typing never plays audio, explicit preview
shows a redacted error, and neither notification permission nor Jenkins
is contacted. Native macOS acceptance plays a generated silence file with
spaces and punctuation in its filename, then retries the removed file to
verify failure. The same fixture asserts single-operation admission.

Review found that feedback could remain visible after editing the path.
The widget now clears the old result on edit and locks the path during
the operation. The timeout regression checks that an owned child is torn
down promptly. Preview and publisher verification share the same
kill-and-reap guard.

The first aggregate coverage run identified an unreachable macOS setup
error. macOS now constructs its fixed command directly and reports
failures when the process actually starts or runs.
Subprocess outcome tests also cover spawn and wait errors, a nonzero exit,
timeout and success. The instrumented preview tests also cover absolute
and relative paths, supported and unsupported extensions, and the
redacted messages for all three error categories.

The clean macOS gate passed 603 executions, including native audio,
window and tray smoke. It measured 100% of 9,902 production lines,
1,048 functions and 15,033 regions. Formatting, strict Clippy and
Windows GNU source and Clippy checks passed. The fixed PowerShell script
also parsed locally. Native Windows WAV playback remains unverified.
