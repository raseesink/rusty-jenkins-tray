## Context

See proposal.md. InstanceGuard resolves settings aliases and holds an OS-backed exclusive file lock outside the native event loop until service teardown. Duplicate foreground startup currently returns AlreadyRunning; background duplicates return success. NativeApp's logic callback continues running while hidden. Existing Action::Open reveals/focuses the current page without resetting monitoring or starting services.

## Goals / Non-Goals

**Goals:** Reuse that exact session for ordinary duplicate foreground launches, including custom settings identities, without a network server or another settings writer.

**Non-Goals:** Notification callback/protocol registration, project navigation payloads, authentication actions, guaranteed physical OS focus acknowledgement, or replacing lock-based ownership with a marker file.

## Decisions

- Use one fixed empty `.instance.open` mailbox beside the resolved configuration. Creating it with create_new submits a single idempotent Open request. An existing regular empty marker coalesces repeated requests; directories, symlinks and nonempty files are rejected without overwrite or truncation. Reserve this suffix as a configuration target, like the existing lock suffix.
- A requester resolves the same target and confirms another cooperating owner before submitting. If the owner has already exited, return an explicit failure rather than start a second monitor in this duplicate path. Submission is asynchronous: success means queued, not a guarantee the owner remains alive or the OS honors focus.
- The owner removes a valid marker and invokes its existing Open action on the event thread. A pending request remains scoped to the same settings until consumed, including across an owner crash. This is deliberate idempotent reveal intent, not a build/action replay. Background startup still creates an initially hidden window; a pending explicit Open request can subsequently reveal it. Background duplicates never submit a marker.
- Retain an Arc of the guard outside the event loop through teardown and give NativeApp another reference for polling. Quit stops consuming/acting on requests. A mailbox failure reveals one fixed redacted error and disables mailbox polling for that session, while the outer ownership guard and normal tray/monitor remain intact. Never repeatedly refocus because a conflicting artifact persists.
- Add a narrow filesystem boundary for deterministic create/stat/remove error tests. Real cross-process tests prove submission and consumption; native adapter logic tests prove Open command wiring, report/pending-state preservation, failure and shutdown handling. Existing real native smoke checks remain unchanged and fixture mode never creates these artifacts.

## Risks / Trade-offs

- Owner exits after request admission → a queued reveal can be consumed by the next owner of the same settings; no services start in the duplicate process.
- Uncooperating local writer changes the mailbox during inspection → never parse payloads or follow it, and treat create/remove failures explicitly. Only revealing the same user's window is authorized by this protocol.
- Mailbox calls add filesystem work on the event loop → fixed single-file metadata/removal operations at the existing repaint cadence, no blocking request wait or worker join.
- Local native focus requests mistaken for actual Windows proof → keep Windows native/full-coverage/package tasks open, even after cross-target checking passes.

## Migration Plan

No configuration schema change. Commit plan, fail mailbox/duplicate/native-logic tests, implement and run full macOS/native 100% coverage plus Windows source check, commit implementation, review/fix/commit, sync/archive and reassess notification activation separately.
