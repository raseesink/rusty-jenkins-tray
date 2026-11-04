## Context

PollReport already exposes selected jobs, last snapshots, errors and monotonic timing. The original ProjectActivity compares builds and results; TrayNotifier offers result/project acknowledgement. The policy must run independently of native notification APIs and preserve raw polling state.

## Goals / Non-Goals

**Goals:** One session-owned state machine with typed events and acknowledgement-aware tray aggregation, usable by the forthcoming desktop event loop.

**Non-Goals:** Native notification/sound delivery, text localization, preference persistence, acknowledgement persistence and culprit/cause enrichment.

## Decisions

- Add a notification module consuming PollReport. Keep poller/renderer contracts unchanged; desktop code must filter obsolete worker request IDs before passing reports to the policy, as documented by polling.
- Track highest observed build number and last known completed result per JobKey. Seed the first fresh snapshot silently, including absent build details. Ignore lower-number responses, duplicate starts/completions and unknown/not-built completion results. Retain the last completed result across a running build and read errors. Use lastBuild building when present, otherwise job activity; use lastBuild result for completion, since color may describe a preceding build.
- Emit owned typed records (key, label components, build number, result, kind). Use enabled plus a set of muted kinds. Advance history before applying filters so enabling delivery cannot replay old builds.
- Store session project acknowledgement and build acknowledgement by key. Build acknowledgement captures completed number/result; expire when fresh build identity/result changes. Require matching negative job health to avoid acknowledging inconsistent data. Fresh acknowledged health contributes successful; build acknowledgement preserves activity, project acknowledgement silences activity. Stale state always uses raw status.
- Reconcile all state against report selection, including cancelled reports. Cancellation advances no history. Keep acknowledgements during read errors so the same acknowledged build can recover without requiring another click.
- Cover transition matrices and multi-step histories with deterministic reports, plus one actual Poller-to-policy integration. Exercise every production line/function/region without exclusions.

## Risks / Trade-offs

- [Build number reset] → Lower-number snapshots do not emit activity; removing/reselecting a recreated job resets its baseline. Surface this session limitation in docs.
- [Concurrent Jenkins builds] → LastBuild can skip intermediate builds; report only observed activity without inventing events for unseen completions.
- [Original acknowledgement is result-based] → Bind build acknowledgement to exact build number/result so a new failure is visible; retain explicit project acknowledgement for longer silencing.
