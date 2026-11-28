## Context

The detailed and compact layouts share reporting and job controls. Today the desktop keeps the layout in memory, while the existing settings store already saves presentation choices such as theme.

## Goals / Non-Goals

Remember the layout per settings file and preserve the current monitoring session when it changes. Search, sort order and expanded rows continue to be session choices.

## Decisions

- Store an optional default-false boolean in the current settings version. Use the loaded configuration as the source of truth and preserve it when importing legacy preferences.
- Save the monitor checkbox through the existing store before updating the view. Reuse the presentation-only settings path. In a session without a settings store, apply the toggle in memory.
- Close the compact row disclosure on an applied layout change and retain it on a failed save.

## Risks / Trade-offs

Persisting the toggle introduces a storage failure path. Keep the previous checkbox and layout active and report a retryable error below the monitor controls.
