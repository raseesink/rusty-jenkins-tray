## ADDED Requirements

### Requirement: Identify jobs in the native tray tooltip

The native tooltip SHALL keep the existing aggregate status as its first line. It SHALL show the effective health or activity and monitored path of up to two jobs with indeterminate, unstable, failed, building or stuck status. Order SHALL prefer higher health severity, then stuck and building activity, then stable job identity. An omitted-job count SHALL describe the remainder. Jobs without qualifying effective status SHALL leave the existing header alone. Job detail SHALL derive from monitored paths and effective statuses. The formatter SHALL replace control characters, Unicode line separators and directional controls in paths with spaces. It SHALL NOT add controller URLs, credentials, build descriptions or queue reasons. The tooltip SHALL fit 127 UTF-16 units without splitting a Unicode scalar and preserve the status header and omitted count when abbreviating paths.

#### Scenario: Several Jenkins jobs need attention
- **WHEN** three observed jobs qualify for the tray summary
- **THEN** the tooltip names the first two in priority order and reports one more

#### Scenario: Long Unicode names
- **WHEN** qualifying job paths exceed the available tooltip space
- **THEN** the header and count remain readable and both paths fit the native limit
