# Tray presentation Specification

## Purpose

Present Jenkins health and activity consistently as tray icon pixels and readable text across supported desktop platforms.

## Requirements

### Requirement: Health icon
The system SHALL provide a transparent 32 by 32 RGBA icon with a smooth-edged health-colored badge and a contrasting glyph. Successful SHALL be green with a check, unstable yellow with an exclamation, failed red with a cross, and unknown/disabled/aborted/indeterminate gray with a question mark. Activity SHALL NOT change the health color or glyph.

#### Scenario: Every health result
- **WHEN** any supported result is rendered
- **THEN** its health color and glyph are visible and the icon corners are transparent

### Requirement: Readable tray status
The system SHALL provide a tooltip beginning with Jenkins and naming the exact result (Unknown, Disabled, Aborted, Successful, Indeterminate, Unstable, Failed), followed by Building and Stuck when their respective flags are true. It SHALL distinguish every result even when colors/glyphs are shared.

#### Scenario: Building failed job is stuck
- **WHEN** failed, building, and stuck are supplied
- **THEN** the tooltip is "Jenkins: Failed | Building | Stuck"

### Requirement: Activity frames
Building icons SHALL have sixteen distinct frames of a softly graded sweep on a persistent activity ring with a 125 millisecond frame interval, repeating every two seconds. Every building frame SHALL be recognizable as active on light and dark backgrounds even when held still. Idle icons SHALL be independent of elapsed time. A stuck status SHALL display an amber badge independently of building. Animation SHALL accept the full range of unsigned 64-bit elapsed milliseconds without overflow.

#### Scenario: Building progression
- **WHEN** a building icon is rendered at 0, 125, and 2000 milliseconds
- **THEN** the first two frames differ and the first and last frames match, retaining the same health disk and glyph

#### Scenario: Idle stuck
- **WHEN** a stuck but idle status is rendered
- **THEN** the stuck badge appears and time does not change the icon

#### Scenario: Frozen building frame
- **WHEN** the system tray displays any one building frame without advancing
- **THEN** its visible ring distinguishes it from the corresponding idle health icon

### Requirement: Identify jobs in the native tray tooltip

The native tooltip SHALL keep the existing aggregate status as its first line. It SHALL show the effective health or activity and monitored path of up to two jobs with indeterminate, unstable, failed, building or stuck status. Order SHALL prefer higher health severity, then stuck and building activity, then stable job identity. An omitted-job count SHALL describe the remainder. Jobs without qualifying effective status SHALL leave the existing header alone. Job detail SHALL derive from monitored paths and effective statuses. The formatter SHALL replace control characters, Unicode line separators and directional controls in paths with spaces. It SHALL NOT add controller URLs, credentials, build descriptions or queue reasons. The tooltip SHALL fit 127 UTF-16 units without splitting a Unicode scalar and preserve the status header and omitted count when abbreviating paths.

#### Scenario: Several Jenkins jobs need attention
- **WHEN** three observed jobs qualify for the tray summary
- **THEN** the tooltip names the first two in priority order and reports one more

#### Scenario: Long Unicode names
- **WHEN** qualifying job paths exceed the available tooltip space
- **THEN** the header and count remain readable and both paths fit the native limit
