## Context

The monitor already filters each controller's jobs before rendering either layout. The report contains timestamps for all three existing build references. A local sort can reuse those observations and keep the original job keys.

## Goals

- Make the current sort discoverable and usable with the keyboard.
- Keep missing or unrepresentable dates below dated rows. Use existing URL order for ties.
- Preserve the default and avoid settings migrations or reloads.

## Decisions

- Show a labelled selector near search. Date choices sort newest first. The selector remains session-local.
- Compute one key per visible row when sorting. Compare validated UTC dates and use stable sorting to preserve the input order for equal keys.
- Keep stale retained snapshots eligible for date sorting and show the existing stale cue.
