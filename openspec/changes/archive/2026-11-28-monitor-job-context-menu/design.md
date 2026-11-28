## Context

The monitor already computes browser destinations and current build targets for each displayed job. Its buttons and confirmation handlers are the existing admission boundary.

## Goals / Non-Goals

Add a shortcut to card actions and preserve title disclosure and double-click navigation.

## Decisions

Render card controls and popup controls through one job action module. Translate both into the same typed intent and dispatch after navigation guards. Compute the action target from the row identity and use the existing operation handlers.

Keep one menu owner by normalized job identity. Use the existing desktop widget library's popup keyboard and dismissal behavior, anchored to the title to work without a pointer. Clear the owner when the row is no longer rendered or the monitor is dismissed.

## Risks / Trade-offs

A refresh or same-frame navigation can invalidate work. Cover keyboard, mouse, disappearing rows and deferred dispatch in integration tests.

## Migration Plan

No stored preferences are required.
