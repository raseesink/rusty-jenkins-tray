## 1. Tray build status

- [x] 1.1 Reproduce the missing controller identity with a failing UI test for the same job path and display name on two configured controllers.
- [x] 1.2 Render the canonical address for each configured row and run the tray status regressions.

## 2. Verification

- [x] 2.1 Check row association and wrapping at minimum width, run the macOS coverage gate and link the Windows development app and tests.

The minimum-window regression covers an encoded controller context path and checks that the address stays with the correct job. The macOS arm64 gate passed 691 test executions, including six explicit native tests. Production coverage reached 100% across 11,543 lines, 1,230 functions and 17,611 regions. Windows x64 checks linked the development app and 67 test executables. Interactive tray clicks and Windows runtime execution remain unverified for this change.
