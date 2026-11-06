## Context

See proposal.md for motivation. Desktop already owns revision filtering, terminal worker/tray state and responsive shutdown. egui exposes an explicit copy-text platform command. Package metadata is compiled from Cargo; no separate version source is needed. The original logging helper includes raw exception/path data, so its implementation is inappropriate for the new support surface.

## Goals / Non-Goals

**Goals:** Keep collection and snapshot generation synchronous but bounded, privacy enforced by input types, and monitoring active on About.

**Non-Goals:** Persistent startup logs, all-service diagnostics, arbitrary text logging, remote telemetry, full machine inventory, build commit identity and update checks.

## Decisions

- Use a closed Event enum with counts/booleans only and a private VecDeque capped at 64. Render fixed strings through an explicit match. Do not redact arbitrary strings after collecting them: they should never reach the journal.
- Record reports only after existing revision admission, count errors rather than copying report/job content. Record terminal worker failure on its first transition; tray failure already has a one-way availability transition.
- Build each support snapshot from current aggregate configuration counts and the journal plus compile-time Cargo/OS/architecture constants. No filesystem, credential or network calls are involved.
- Use an About page ahead of the current Settings/monitor branch, with a single Back button restoring the underlying page. This avoids a modal covering destructive action confirmations. Dismiss pending confirmations/drafts when opening About through the existing Hide cleanup pattern as appropriate; keep worker services running. Hide and Quit close About. Disable further actions after Quit through the existing action guard.
- Copy through egui only on explicit click; acknowledge 'Copy requested' because the platform integration offers no delivery acknowledgement. No automatic clipboard reads or writes.

## Risks / Trade-offs

- [Counts cannot pinpoint a controller or exact HTTP failure] → Keep existing local row errors; explain the report's intentionally limited scope. Broader typed diagnostic categories can be a future cycle.
- [Memory history disappears on a crash or startup failure] → State the limitation; persistent startup diagnostics remain a separate design rather than pretending to replace rolling logs fully.
- [About could hide a confirmation/draft] → Clear pending confirmations and sensitive drafts on navigation, and test Hide/Quit and Settings return.
- [macOS verification does not prove Windows clipboard behavior] → Widget-test the platform command, run native macOS smoke; record Windows runtime as unverified.

## Review refinement

Widget events can arrive in one frame. Stop rendering Settings controls after About opens, and discard deferred monitor UI commands before dispatch. This navigation guard does not stop accepted workers. Regression tests insert both AccessKit requests directly into one RawInput; ordinary queued harness clicks are processed in separate frames and cannot prove this precedence.
