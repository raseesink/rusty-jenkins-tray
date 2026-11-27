## Context

The monitor already filters and sorts observations per controller. Detailed and compact layouts share the group and job rendering loop.

## Goals

Keep multi-controller monitoring easy to scan and use the same group disclosure across both layouts.

## Decisions

- Store collapsed controller endpoints in desktop session state. Discard entries when the controller is removed or relocated.
- Preserve the name and address at the group heading. Provide a disclosure indicator and expose expanded state to assistive technology.
- Skip rows immediately for collapsed groups. Count matching observations before disclosure so empty messages remain accurate.
- While search is active, use ordinary headings and display matching rows. Keep unfiltered disclosure state for when the query is cleared.

## Risks and trade-offs

Duplicate display names need independent widget identities. Verify keyboard focus and wrapping at the minimum window size, and keep build state independent of presentation.
