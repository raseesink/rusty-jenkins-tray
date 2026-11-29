## Why

The original app kept logs across sessions. The Rust app persists startup and
shutdown observations, while a terminal worker or tray failure disappears
from support evidence when the app exits.

## What Changes

- Preserve fixed worker and tray failure observations in the existing local journal.
- Write runtime observations off the UI thread and keep incomplete-session detection.

## Capabilities

### Modified Capabilities

- `startup-diagnostics` retains two terminal desktop service failure categories.

## Impact

The native desktop lifecycle, its bounded journal, and diagnostics documentation.
