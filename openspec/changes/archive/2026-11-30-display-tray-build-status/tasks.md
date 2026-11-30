## 1. Tray navigation and build status

- [x] 1.1 Add failing menu and UI regressions for the status action, state preservation and grouped job/build metadata.
- [x] 1.2 Wire the native command and render the summary from accepted monitoring state. Verify the menu and UI regressions pass.

## 2. Verification

- [x] 2.1 Review status, navigation and preview isolation against the spec. Fix any findings with regression coverage.
- [x] 2.2 Validate the change, pass strict production coverage, and exercise native and Windows cross-platform checks available on the development host.

Strict OpenSpec validation, formatting and macOS Clippy passed. The macOS
coverage gate passed 689 test executions, including the native tray and signed
bundle smokes, and covered all 11,535 production lines, 1,230 functions and
17,599 regions. The Windows LLVM cross-check passed locked checks and Clippy,
and linked the GUI executable and all 67 test executables. Native Windows
execution and an interactive macOS click on the new tray item remain unverified.
