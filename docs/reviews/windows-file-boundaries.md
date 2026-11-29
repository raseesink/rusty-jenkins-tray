# Windows sound and archive validation

Native x64 MSVC acceptance of `28a04f8` passed 663 ordinary test executions, four desktop smokes, four credential tests and one audio test. The strict coverage check found two missing lines and five missing regions. Four regions were in Windows WAV playback and one was in the validation of an opened archive handle.

The regression tests initially failed to compile against the missing internal test seams. The sound tests now reject a UNC WAV path and missing or relative system roots without changing the shared environment. Normal Windows playback still resolves the system root at the call site. Archive inspection still checks the path before opening and verifies the opened handle before using its length.

Review of the clean run at `5c9dff7` found one uncovered region in the strict summary. LLVM recorded the directory rejection in the unit-test copy of the function and regular files in the application library copy. A second test now replaces the directory entry after opening a regular file, then checks that validation returns the original length and bytes. This covers both outcomes in the same compiled copy and exercises the reason for validating the handle.

All three focused tests passed. The incremental native report reached 11,138/11,138 lines, 1,190/1,190 functions and 16,980/16,980 regions.

The clean `fb36a12` run covered both file boundaries and exposed a separate uncovered return in `AlertService::queue_management`. The test retried its permission request after releasing the worker, so it only exercised the rejection if the worker had yet to drain the queue. The test now submits a permission check while the full queue is held, asserts `QueueFull`, and verifies that no management request becomes pending. Its worker wait is bounded, and the separate delivery test waits for the granted send before stopping the worker.

The clean Windows x64 MSVC acceptance run at `8fb353ca7b376aaf492102e4b509a0642f9fdcd8` passed formatting, strict Clippy, 666 ordinary test executions, four desktop smokes, four Credential Manager tests and one audio test. Strict production coverage passed with 11,138/11,138 lines, 1,190/1,190 functions and 16,980/16,980 regions across 75 source files. The desktop tests included the shell-launched error dialog, duplicate-instance routing and native tray lifecycle.

The same run built the static-CRT portable ZIP and passed byte-for-byte archive verification and the extracted application smoke. Both theme captures were saved, and the source revision was checked again after packaging. The evidence is under `target/windows-acceptance/win-8fb353c-desktop/`. The ZIP SHA-256 is `9b40fb35af95e8c8fc315ab18f25a8e247ec08abd5a9caa52a79163b92bad724`. The run used the signed-in user's desktop and per-user registry access. The earlier restricted run failed the registry fixtures and the separate extracted launch. The interactive toast click remains a separate acceptance check.
