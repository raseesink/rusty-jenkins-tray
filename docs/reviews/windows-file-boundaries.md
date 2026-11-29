# Windows sound and archive validation

Native x64 MSVC acceptance of `28a04f8` passed 663 ordinary test executions, four desktop smokes, four credential tests and one audio test. The strict coverage check found two missing lines and five missing regions. Four regions were in Windows WAV playback and one was in the validation of an opened archive handle.

The regression tests initially failed to compile against the missing internal test seams. The sound tests now reject a UNC WAV path and missing or relative system roots without changing the shared environment. Normal Windows playback still resolves the system root at the call site. Archive inspection still checks the path before opening and verifies the opened handle before using its length.

Review of the clean run at `5c9dff7` found one uncovered region in the strict summary. LLVM recorded the directory rejection in the unit-test copy of the function and regular files in the application library copy. A second test now replaces the directory entry after opening a regular file, then checks that validation returns the original length and bytes. This covers both outcomes in the same compiled copy and exercises the reason for validating the handle.

All three focused tests passed. The incremental native report reached 11,138/11,138 lines, 1,190/1,190 functions and 16,980/16,980 regions.
