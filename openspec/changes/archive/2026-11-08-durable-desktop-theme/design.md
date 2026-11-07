## Context

See proposal.md. Configuration uses a strict version-two JSON document with optional boolean preference defaults; version-one documents load explicit defaults. Desktop currently initializes dark=false and mutates that field directly from its checkbox. ControllerSettings owns atomic store writes and busy admission during import. The settings_changed local-only path already preserves monitoring for label, icon and update-check preferences.

## Goals / Non-Goals

**Goals:** Retain the existing explicit theme across restart, commit before applying it and keep polling/alerts independent of appearance.

**Non-Goals:** OS-theme following, new palettes, renderer policy changes or migrating a theme from upstream files that have no compatible choice.

## Decisions

- Add optional boolean dark_theme to version-two storage, default false; version one also loads false. Use the existing atomic write transaction and strict serde validation. A new schema version is unnecessary because the existing optional preference pattern supports old files without rewrite.
- Initialize Desktop.dark from its configuration. In the existing monitor checkbox, edit a temporary draft and commit through a dedicated settings setter before applying via settings_changed. Storeless fixture/library sessions retain their explicit session-only checkbox. Keep fixture screenshot theme changes session-only.
- Show a fixed retryable theme-save error beside the monitor controls. Failed or import-suspended writes retain the checkbox, committed preference and active palette. An unchanged setter call performs no write. Use the existing store's suspension check rather than inventing a second mutation lock.
- Include theme in local-only reconciliation and apply the committed dark flag on general settings reconciliation too. Appearance-only saves preserve revision, report, acknowledgements, activity, pending work and alert delivery. Existing direct session-only fixture theme changes remain effective until an actual settings reconciliation.
- Preserve local dark_theme during legacy preference replacement: neither upstream JSON nor properties encodes the Rust theme, so source defaults must not overwrite the local choice.

## Risks / Trade-offs

- Save fails after checkbox draft changes → never bind the widget directly to effective dark; rerender the committed choice and error.
- Theme change accidentally follows the monitoring-reset path → regress saved report/activity/acknowledgements and refresh counts.
- Theme changes during import write ownership → use existing ConfigStore admission and test Busy.
- Native captures prove only macOS rendering here → keep Windows renderer/native verification pending in its existing change.

## Migration Plan

No rewrite on read. Commit planning, fail restart/rollback/widget regressions, implement, pass full native/100% coverage gates, review/fix/commit, sync and archive this independent feature while retaining pending Windows/publisher changes.
