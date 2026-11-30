## Context

The monitor already displays saved controllers with zero selected jobs, even during polling and with an active job search. Settings owns the committed store, selected controller, and revision-tagged project discovery. The original app kept the server list near its project picker.

## Goals

Help users move from a saved controller to its project choices with one action and reach project search at the minimum supported window size.

## Decisions

- Bind the action to the card's saved controller address. Resolve that identity against the Settings store before changing pages. Defer navigation until the current monitor render has finished.
- Select the controller with the established Settings path so credential drafts and older discovery results follow the existing rules. Request one focus and scroll transition when the picker renders.
- Use the normal picker to persist job choices. Opening the picker does not publish a polling revision or select a job.

## Risks / Trade-offs

The monitor can still show a saved controller when Settings is unavailable. A disabled action makes that state explicit. Scope the focus request to one render so it does not steal focus while discovery updates or on later Settings visits.
