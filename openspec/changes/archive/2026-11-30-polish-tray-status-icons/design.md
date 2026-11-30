## Context

Both native adapters already install RGBA frames through the same tray API. The desktop deduplicates by status and phase, and the optional window icon consumes the same pixels. Fixture smoke tracks which frames reached the native adapter.

## Decisions

Draw an antialiased circular badge and high-contrast strokes for the four result families. Use a dark outline and lighter interior on the activity ring for mixed system backgrounds. A softly feathered highlight makes a full revolution in sixteen steps at 125 ms per frame. The track is present in every frame, so activity remains recognizable if the shell freezes or skips an update. Give the little amber stuck badge a contrasting separator and keep it clear of the central health symbol.

Share phase calculation between renderer and desktop. Expand native smoke evidence to require all sixteen successful frame installations. Preserve tooltip deduplication and hidden-window redraw behavior.

## Risks / Trade-offs

Shell scaling can blur thin strokes. Review composites at tray size on light and dark backgrounds, and verify real icon replacement on each available platform. The shell controls actual presentation cadence.
