## Context

The monitor already uses the same status rendering closure in full and compact rows. It colors the native tray tooltip text and attaches build details. The tray tooltip has a separate product prefix and bounded job summary.

## Goals / Non-Goals

Preserve raw observations, existing tooltip details and keyboard operation while creating a distinct badge surface. Tray status and polling policy are outside this presentation change.

## Decisions

- Share the result and activity wording between the row and tray. Use the product prefix only in aggregate surfaces.
- Render a noninteractive rounded surface around a text label, with a subtle tint derived from the existing result palette. Preserve the one accessible status label and use the same badge function in both layouts.
- Use the existing wrapping layout and validate colors directly in both themes. Validate the actual row widgets and capture a native smoke view.

## Risks / Trade-offs

Long compound states add width to compact rows. The existing wrapped layout keeps the observations reachable on a narrow window.
