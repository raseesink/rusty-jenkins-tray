## Context

The Windows implementation resolves PowerShell from SystemRoot and checks a WAV path before launching it. Saved archive inspection preflights the path and verifies metadata again on the opened handle.

## Goals / Non-Goals

Exercise each rejection deterministically on Windows. Preserve the existing platform behavior and user-facing messages.

## Decisions

Pass the system root into the Windows playback implementation to test missing and relative roots without editing the process environment. Exercise the post-open check with an owned directory handle, keeping both file checks in the normal call path.

## Risks / Trade-offs

A filesystem race would make a timing-based test unreliable. A directory handle explicitly opened by the fixture exercises the same metadata check independently of scheduling.
