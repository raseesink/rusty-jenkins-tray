## Context

Windows registers one activation ticket per owned notification. The service
uses one coalescing Open bit, independently closable on shutdown. Ticket
retirement previously stored a flag without serializing the Open write.

## Goals / Non-Goals

- Make a registration unable to publish after retirement completes.
- Keep the callback nonblocking and preserve the application's shutdown policy.
- Keep actual OS click acceptance in the parent notification change.

## Decisions

- Protect each ticket's live/retired state with one short critical section.
  Use a nonblocking lock attempt from callbacks. If a concurrent callback
  owns the ticket, that callback is responsible for the same coalesced Open
  intent. Contention with retirement and poisoned state reject the request.
- Hold the ticket guard until the atomic Open request is published. Retirement
  acquires the same guard on the backend worker and retires before removing
  WinRT's handler. No UI, filesystem, network or OS operations occur under
  this guard.
- An already accepted Open intent remains queued until consumption or service
  close. The service can close without acquiring any ticket guard.

## Risks / Trade-offs

Retirement may wait for an overlapping callback's short critical section.
The callback never waits for the retirement operation.
