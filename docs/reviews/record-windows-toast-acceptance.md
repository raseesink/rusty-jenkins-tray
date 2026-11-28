# Recorded Windows toast acceptance review

The initial contract test failed because the runner recorded no manual probe
selection. The runner now accepts `-InteractiveToast` and records the option
in `result.json`. It runs the exact ignored x64 test after package smoke,
shows its prompts and retains `interactive-toast.log`. Completion requires
one passing test and each of the three click witness lines. An ordinary run
keeps the original automated stage order.

PowerShell fixtures verify the default and opt-in paths, zero tests, missing
witness output and a failed process. The failure cases retain automated
coverage and package evidence. The actual command refuses to start on macOS
before creating an evidence directory.

Review reproduced an attempt to run the manual test after the checkout
changed during packaging. The new source check prevents that attempt and
records the failing stage. A source change during the manual check still
fails the final source check while retaining the toast log.

A real libtest process with fixture witness output confirmed the exact
argument order and the PowerShell log format. Windows GNU checking and
Clippy passed. The Windows test compilation placed the exact probe path in
x64 COFF objects. The optional link attempt stopped because the local
llvm-mingw installation lacked the Rust GNU target's libgcc and libgcc_eh
archives. Interactive Windows activation still requires the signed-in
Windows session and actual clicks.

Both macOS gates passed 653 test executions, with all 10,869 lines,
1,157 functions and 16,566 regions covered. The Intel gate ran under
Rosetta. All 48 OpenSpec capabilities passed strict validation.
