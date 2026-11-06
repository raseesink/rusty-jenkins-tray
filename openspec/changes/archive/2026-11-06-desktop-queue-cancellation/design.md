## Context

See proposal.md. `BuildActions` already serializes run and numbered abort, captures operation identity and joins responsively. `Desktop` validates abort observations and drops confirmations on navigation/removal. Queue snapshots and a one-shot controller cancellation API now exist; this change connects them without changing HTTP semantics.

## Goals / Non-Goals

**Goals:** Complete a deliberate desktop queue action with the same admission and shutdown guarantees as numbered abort, preserving exact identity even when a job is building and queued simultaneously.

**Non-Goals:** Parameter forms, automatic cancellation, final-state prediction, live-controller certification or unsupported platform claims.

## Decisions

- Add `QueueTarget` with private job/ID fields and an observed constructor. Require a positive Java-long-compatible ID, usable report/snapshot and no job error. Keep monitor health/selection checks in the desktop, where those states live. This avoids treating color or stuck state as identity.
- Extend `BuildSource` and `BuildOperation` with queue cancellation and submit through `BuildActions::request_cancel_queue`. Validate the selected job URL before resolving controller credentials; use only the new controller endpoint. A separate worker would permit conflicting writes and complicate shutdown.
- Put queue confirmation logic in a small desktop module and use a separate captured target, clearing the other prompt when either opens. Reuse existing dismissal points and a scrollable centered window. Validate again on Confirm; never overwrite its captured ID from a later report. Keep cancellation independent of running-build eligibility.
- Add explicit queue-specific pending/success/error rendering, retaining existing run/abort wording. Special-case queue 404 only in queue feedback so run/abort failures keep their semantics. Acknowledgement reuses the existing success-triggered fresh monitoring path.
- Test pure eligibility and captured worker identity, controller-vault/HTTP wiring, actual widget keyboard/mouse paths and responsive session lifecycle. Render a native fixture confirmation for visual inspection. Preserve full source coverage and native smoke checks.

## Risks / Trade-offs

- Observation races with Jenkins → exact ID, revalidation and honest 404/uncertainty; no fallback abort or implicit replacement.
- Very long controller/job identity can obscure controls → bounded-height scrollable prompt; verify dismissal remains reachable in a small window.
- Multiple prompt types → opening either discards the other and dismissal clears both; test navigation and same-frame confirmation.
- Platform/source gates are local evidence → keep Windows and live Jenkins limitations explicit.

## Migration Plan

No settings or credential schema change. Additive UI and source-trait change within this unpublished application. Reverting this cycle leaves the client/read support intact.
