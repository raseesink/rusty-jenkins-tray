## ADDED Requirements

### Requirement: Launch the Windows tray app as a GUI application

The Windows desktop executable SHALL use the Windows GUI subsystem so launching it does not allocate an extra console. Launch failures SHALL return a failing process status. If stderr is provided, the executable SHALL write the existing fixed redacted diagnostic there. If stderr is unavailable, the Windows executable SHALL show that diagnostic in a native error dialog. macOS and other application binaries SHALL retain their entry point behavior.

#### Scenario: Launch the app from the Windows desktop

- **WHEN** Windows starts the desktop executable
- **THEN** the operating system treats it as a GUI application and the existing tray and window startup continues

#### Scenario: Launch with invalid settings and no stderr

- **WHEN** the Windows executable cannot read the selected configuration and stderr is unavailable
- **THEN** it displays a native error dialog with the fixed configuration error and exits unsuccessfully after dismissal

#### Scenario: Capture launcher errors

- **WHEN** the launcher exits with an error and the parent provides stderr
- **THEN** the parent can capture the same redacted diagnostic without dismissing a dialog
