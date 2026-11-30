## MODIFIED Requirements

### Requirement: Health icon
The system SHALL provide a transparent 32 by 32 RGBA icon with a smooth-edged health-colored badge and a contrasting glyph. Successful SHALL be green with a check, unstable yellow with an exclamation, failed red with a cross, and unknown/disabled/aborted/indeterminate gray with a question mark. Activity SHALL NOT change the health color or glyph.

#### Scenario: Every health result
- **WHEN** any supported result is rendered
- **THEN** its health color and glyph are visible and the icon corners are transparent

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
