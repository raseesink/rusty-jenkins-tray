## Context

In mac-usernotifications 0.3.1, the two-phase send queues registration of
a response sender on the library worker. The response guard may be dropped
before that worker runs. Rusty Jenkins Tray currently uses no macOS responses.

## Goals / Non-Goals

- Avoid allocating a response registration for macOS delivery.
- Preserve the five-second wait, permission model, sound and fixed errors.
- Keep positive OS presentation and future response support in separate work.

## Decisions

- The adapter's scheduling helper returns a delivery identifier. Use the
  dependency's delivery-only function, which passes no sender to its worker.
- Continue to discard the successful identifier in the application adapter.
  The wait still bounds the application's operation. The OS may proceed with
  an already-submitted notification after the wait has expired.

## Risks / Trade-offs

The delivery identifier records scheduling only. Neither the helper nor the
bounded wait measures visible presentation.
