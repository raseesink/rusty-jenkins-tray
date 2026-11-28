## Context

The alert worker already serializes permission operations and native notifications through a bounded queue. Settings already reports that worker's state.

## Goals / Non-Goals

Build a reusable playback path and verify it through explicit preview. Per-event playback, persisted paths and legacy import follow in a separate change.

## Decisions

Use a management command so the worker admits one preview and can discard queued operations on Quit. Preserve the last observed permission and show a separate preview result. Keeping playback in the worker gives preview the same event-thread and shutdown boundaries as native alerts.

Use Apple's fixed afplay executable and Windows' system PowerShell with a fixed encoded script. Pass the path as a literal argument on macOS and through the child environment on Windows. Open it as a file stream for SoundPlayer. Absolute paths avoid shell interpretation and child working-directory dependence. The Windows adapter accepts drive-rooted paths so shared UNC and device namespaces are excluded.

## Risks / Trade-offs

Starting a native player can fail or take too long. Bound the command, discard process output to keep path details private, and kill and reap the child on timeout.

## Migration Plan

No settings migration is needed.
