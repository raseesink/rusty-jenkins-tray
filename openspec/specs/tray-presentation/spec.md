# Tray presentation Specification

## Purpose

Present Jenkins health and activity consistently as tray icon pixels and readable text across supported desktop platforms.

## Requirements

### Requirement: Health icon
The system SHALL provide a transparent 32 by 32 RGBA icon with an opaque health-colored disk and a contrasting glyph. Successful SHALL be green with a check, unstable yellow with an exclamation, failed red with a cross, and unknown/disabled/aborted/indeterminate gray with a question mark. Activity SHALL NOT change the health color or glyph.

#### Scenario: Every health result
- **WHEN** any supported result is rendered
- **THEN** its health color and glyph are visible and the icon corners are transparent

### Requirement: Readable tray status
The system SHALL provide a tooltip beginning with Jenkins and naming the exact result (Unknown, Disabled, Aborted, Successful, Indeterminate, Unstable, Failed), followed by Building and Stuck when their respective flags are true. It SHALL distinguish every result even when colors/glyphs are shared.

#### Scenario: Building failed job is stuck
- **WHEN** failed, building, and stuck are supplied
- **THEN** the tooltip is "Jenkins: Failed | Building | Stuck"

### Requirement: Activity frames
Building icons SHALL have eight distinct frames of an orbiting white indicator with a 125 millisecond frame interval, repeating every second. Idle icons SHALL be independent of elapsed time. A stuck status SHALL display an orange square badge independently of building. Animation SHALL accept the full range of unsigned 64-bit elapsed milliseconds without overflow.

#### Scenario: Building progression
- **WHEN** a building icon is rendered at 0, 125, and 1000 milliseconds
- **THEN** the first two frames differ and the first and last frames match, retaining the same health disk and glyph

#### Scenario: Idle stuck
- **WHEN** a stuck but idle status is rendered
- **THEN** the stuck badge appears and time does not change the icon
