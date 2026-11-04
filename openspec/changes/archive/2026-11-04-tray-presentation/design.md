## Context

The reviewed status library supplies result/building/stuck. The original uses separate icon resources for every result/activity combination and text descriptions; native installation will need RGBA bytes.

## Goals / Non-Goals

**Goals:** A single pure renderer usable by both native adapters; no I/O, clock, or UI runtime needed to test pixels.

**Non-Goals:** Native tray ownership, scheduling, and platform window APIs remain in the shell cycle. This renderer does not claim to validate those APIs.

## Decisions

- Generate a fixed 32×32 byte buffer in Rust rather than carry opaque binary assets. A disk, 5×7 glyphs scaled to 2× pixels, and eight orbit positions are small and inspectable. Use transparent corners for both menu-bar and notification-area backgrounds.
- Palette: green #22C55E, yellow #EAB308, red #EF4444, gray #6B7280; glyphs white. Stuck is a fixed orange #F59E0B square in the lower-right margin, independent of animation.
- Use elapsed milliseconds from the caller, divide before modulo, and reduce to eight frame positions. This avoids a clock dependency and integer overflow. The native shell will schedule frame updates later.
- Return exact labels in the tooltip so shared gray states remain distinguishable without relying on color. Keep the tooltip short enough for Windows tray APIs.
- Test structural pixels, glyph distinctions, every result/activity combination, phase boundaries and wraparound, and idle determinism. Produce a contact sheet from actual rendered buffers for visual review using a temporary test export, not a new runtime feature.

## Risks / Trade-offs

- [32×32 is scaled by native shells] → Inspect actual adapter output later on macOS and Windows; this cycle verifies renderer pixels only.
- [Color alone is insufficient] → Use glyphs plus exact tooltip text.
- [Stuck and building can coexist] → Use separate margins/indicators and test coexistence across all frames.
