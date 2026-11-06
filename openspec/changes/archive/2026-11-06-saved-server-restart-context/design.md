## Context

See proposal.md for the report and current evidence. ControllerSettings persists atomically before publishing changes; native startup resolves the OS settings path, acquires InstanceGuard and reopens that store. The monitor renders server groups only for jobs in an accepted report, so an unselected server is invisible there.

## Goals / Non-Goals

**Goals:** Establish process-separated desktop-save/reload evidence and clarify the known saved-but-unmonitored state without changing selection or persistence policy.

**Non-Goals:** Claiming the user's physical native flow was reproduced, adding storage migrations, changing OS paths, reading or rewriting user settings, or auto-selecting projects.

## Decisions

- Add saved-but-unmonitored cards inside the monitor's existing scroll area. Render directly from accepted configuration, after report-driven rows, so monitored job actions keep priority while report/search timing cannot remove saved-server context. Cards use existing spacing/type/color conventions and have no action side effects; the existing Settings button remains the route to project selection.
- Keep the generic empty-monitor message for compatibility and clarify saved server state separately. Do not show a build status badge for a server with no monitored projects.
- Process tests invoke the current integration-test executable in save and restart modes. Each owns the resolved fixture settings target with the real OS guard; the default resolver receives an isolated OS config root, and an explicit override is tested independently. Save uses actual desktop Settings widgets and Quit, then a fresh process reloads the same target from a different working directory. Fake polling/tray boundaries avoid credentials, network access and real user state. The source path is production; the event environment is headless and does not prove native input delivery.
- A separate failing widget test establishes the presentation gap before implementation. Persistence tests are expected to pass with the current implementation; no invented data-loss failure is needed.

## Risks / Trade-offs

- More visible cards when many servers have no selected projects → retain the existing scroll area and compact group styling.
- New context may explain an apparent loss but not the original report → document the evidence boundary and keep any unreproduced native symptom explicit.

## Migration Plan

No format changes. Existing saved servers appear after rebuilding/restarting. Rollback only removes the extra monitor context.
