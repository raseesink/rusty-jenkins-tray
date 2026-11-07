## Context

See proposal.md and docs/reviews/windows-credential-coordination.md. A single static mutex currently protects vault mutations; native instances additionally retain an OS mutation gate. Both public load methods bypass the mutex. Conditional insertion directly reads within its existing mutation guard. Real native experiments support extending coordination to reads; changing persistence alone did not eliminate failures.

## Goals / Non-Goals

**Goals:** Prevent native reads from overlapping cooperating process mutations, with a single consistent lock order and unchanged read-only filesystem behavior.

**Non-Goals:** New persistence settings, read caching, new retry policy, native gate writes during loads, coordination with external applications, or UI-thread vault operations.

## Decisions

- Extract the existing process mutex acquisition into a private helper shared by public loads and mutation_guard. Retain poison recovery. Both credential types share it across vault instances; no per-entry locks or second mutex can permit backend-wide overlap.
- Keep native guard acquisition only inside mutation_guard. Preserve process-before-native acquisition and native-before-process release. Loads hold only process coordination and cannot fail because another process owns the mutation gate.
- Scope the guard around each load's native access and existing decode path. Conditional insertion keeps its direct entry read under its existing guard, avoiding recursion. Building native entry specifiers remains side-effect-free; audit every get_secret call for the required guard.
- First test exclusion with a controlled store that records whether native get/set/delete can overlap, using synchronization rather than a stress-only assertion. Keep a generated-entry native contention test and unchanged parallel native suite as OS evidence. Do not use scheduling changes as the fix.
- Preserve public error categories and do not retry writes/deletes or turn a stale read into absence. Prefer this small shared-boundary change over a new native worker, provider replacement or persistence migration; revisit those only if native evidence contradicts the candidate.

## Risks / Trade-offs

- Recursive locking would deadlock conditional imports: keep internal entry calls under the existing guard; test stored/kept cases and early failures.
- Reads may wait behind a native operation: continue using existing owned workers and bounded application lifecycle; do not hold this guard across Jenkins HTTP requests or UI work.
- Provider behavior may remain unreliable despite finite stress success: retain all failure assertions, repeat native tests, and report observed limits.
- macOS behavior must remain compatible: use portable process coordination without adding native API calls to reads, and retain platform CI/native verification requirements.

## Migration Plan

No settings or secret migration. Add regressions before implementation; run focused mock and native tests, review locking/zeroization and full quality gates, then sync/archive. Existing entries and persistence modifiers remain unchanged.
