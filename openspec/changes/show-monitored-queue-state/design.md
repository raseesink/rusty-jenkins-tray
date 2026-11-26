## Context

The read API already requests an optional queue item with ID and stuck state. The detailed and compact monitor layouts share a status area.

## Decisions

- Read optional Jenkins `queueItem.why` along with the existing queue fields.
- Present queue presence independently of cancellation eligibility, build result and running state. Preserve the existing stuck bit and tray behavior.
- Render the reason as bounded plain text in the same status area, at most 256 Unicode characters with controls replaced. Suppress queue cues for stale, cancelled and failed worker observations.
