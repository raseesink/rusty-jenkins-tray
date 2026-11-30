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
- Use the ordinary production coverage gate with its existing thresholds.

## Risks / Trade-offs

The automated process check can detect early exit or output pollution.
Animation and interactive menu behavior require observation in an active
desktop session.
