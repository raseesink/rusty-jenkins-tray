## Context

The native gate currently runs fixture smoke for foreground, background and
packaged launches. Smoke drives the lifecycle itself. Preview remains active
for an operator to inspect the status item.

## Goals / Non-Goals

Exercise the packaged preview CLI on macOS and verify its interactive behavior
at the status item. Windows runtime is outside this verification step.

## Decisions

- Use the same development bundle material and runtime identity checks as the
  existing signed runtime test. Keep the native gate free of UI automation
  permissions by checking process lifetime and fixture directory contents in
  the test and recording separate interactive menu-bar observations.
- Poll the child across the existing smoke deadline. Cleanup owns only the
  launched child and waits for termination, including on assertion failure.
- Sample WindowServer metadata throughout the owned preview run. Glow orders the
  root viewport onscreen on its first paint. When macOS asks for UI from a
  hidden session, send a hide command that applies after that paint and omit the
  monitor contents from the frame. Explicit reveal uses the normal tray action.
- Use the ordinary production coverage gate with its existing thresholds.

## Risks / Trade-offs

The automated process check detects early exit, a visible viewport and output
pollution. The native smoke independently exercises real tray icon updates.
Direct pixel inspection or simulated menu clicks require a permitted desktop
session.
