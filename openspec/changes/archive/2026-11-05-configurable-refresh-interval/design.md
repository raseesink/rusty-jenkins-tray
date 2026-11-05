## Context

See proposal.md for motivation. Configuration has strict version-one/two decoding and a single atomic writer. Desktop settings publication clones committed state and requests a fresh opaque worker revision. Worker waits through a completion-relative saturating helper with a fixed 15-second duration.

## Goals / Non-Goals

**Goals:** Add one validated value across persistence, editor and worker without a second timer or writer.

**Non-Goals:** Per-controller timers, pause/disable monitoring, adaptive backoff, startup preferences, changing notification policy or legacy C# import.

## Decisions

- Keep a private whole-second value in Configuration with a validated setter and getter; use 15 as its Default. Add optional `refresh_interval_seconds` to version-two JSON, default absent values, validate after decode, and include it on successful writes. Keep version two because existing optional delivery preferences establish this pattern; reject unknown data as before.
- Accept 1..=1,000,000 seconds. The original Settings control caps at 1,000,000; reject zero rather than creating a busy polling loop.
- Use a text draft and explicit Save refresh interval button in Settings. This supports precise keyboard entry without a filesystem write for each keystroke. Retain draft/error on failure; no-op same values. Keep interval error separate from unrelated controller and notification errors.
- Pass the committed duration into the existing delay helper and worker wait. Keep saturating arithmetic, monotonic completion timing, immediate manual refresh and command coalescing. A successful Settings change uses the current publication path and refresh revision; no new thread or special rescheduling protocol.
- Ensure notification-only publication optimization also compares intervals, so simultaneous interval/event changes cannot strand an old worker schedule.

## Risks / Trade-offs

- [Long waits delay feedback] -> explain seconds-after-completion in Settings, preserve manual Refresh.
- [Malformed settings cause a tight loop] -> range validation in both public mutation and decoding.
- [File save fails] -> existing store keeps committed memory; retain editor draft for retry and do not publish.

## Migration Plan

Older files open unchanged at 15 seconds. Next successful save includes the field. Rollback to an older executable requires removing this optional field because strict older decoders reject unknown fields; other settings remain compatible.
