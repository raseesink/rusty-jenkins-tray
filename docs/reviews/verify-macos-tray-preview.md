# macOS tray preview review

The ad-hoc signed preview launched from a disposable directory on Apple
silicon macOS 26.7.3. The executable required the expected bundle identity
and stayed running past the 20-second smoke watchdog without writing into its
working directory. A WindowServer probe matched the viewport to the owned
process and sampled visibility at about 20 ms intervals during the first two
seconds and about 100 ms intervals afterward.

Before the fix, the viewport appeared despite `--background`. Glow orders the
root window onscreen after the first paint. The macOS UI callback now omits
the monitor while hidden and queues a hide command that applies after the
paint. The refined native probe rejected the old binary and passed on the
fixed bundle. A separate regression checked the issued hide and reveal
commands. Substituting smoke for preview exposed an unwanted output
directory, and incompatible arguments exercised the early-exit check.

The foreground, background and signed macOS smoke tests passed. The
background smoke exercised all sixteen real tray adapter updates while
hidden and produced distinct light and dark captures before clean worker
shutdown. The preview harness separately exercised animation with elapsed
time, Open and cooperative Quit. The signed preview process in the
WindowServer test was stopped by the harness.

Screen Recording and Accessibility permissions were disabled on this host.
WindowServer metadata gives sampled visibility. Menu-bar pixel inspection
and clicking the native preview menu remain interactive checks. The
[desktop instructions](../desktop.md#native-smoke-and-coverage) give the
fixture-only procedure.

Formatting, strict Clippy, strict OpenSpec validation and the Windows GNU
cross-check passed. The macOS coverage gate passed 685 test executions and
100% production coverage with 11,439 lines, 1,222 functions and 17,447 regions
covered. The gate has no project-source exclusions. The Windows runtime
result remains the earlier [native preview review](preview-native-tray.md).
