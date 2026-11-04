## Context

The target repository is empty. Reference sources are `../jenkins-tray/JenkinsTray/Entities/BuildStatus.cs` and `UI/TrayNotifier.cs:DoUpdateNotifier`. The original enum orders severity and ORs building/stuck across projects. Its screenshot shows a server-grouped grid and a two-panel server/project settings window.

## Goals / Non-Goals

**Goals:** Establish a portable, deterministic domain boundary with behavior tests before implementation.

**Non-Goals:** This crate does not own selection, acknowledgements, I/O, or native window lifetimes. Those belong to later adapters and application state.

## Decisions

- Use a dependency-free Rust library, with a result enum ordered explicitly by declaration and a status value containing result/building/stuck. This keeps native APIs outside domain tests; embedding logic in UI callbacks would make exhaustive testing harder.
- Accept optional result text and compare with ASCII case-insensitivity. Map NOT_BUILT explicitly to indeterminate; do not trim malformed API values silently.
- Aggregate over an iterator of status values without allocating. Select the max observed result rather than starting from successful (which would misrepresent empty/disabled-only sets).
- Use integration tests covering every result, the full severity pair matrix, activity combinations, empty inputs, and permutations. Run cargo-llvm-cov with 100% lines/functions/regions and no source exclusions. Native UI behavior will also require platform smoke tests; coverage alone cannot prove it works.
- Configure CI for macOS and Windows. Local results prove this host only; remote jobs must actually run before claiming Windows verification.

## Risks / Trade-offs

- [Unknown is lower than successful in the original] → Preserve compatibility and document this; indeterminate represents a known fetch/result problem.
- [100% coverage can hide weak assertions] → Assert behavior across exhaustive finite input combinations and review tests alongside code.
- [Toolchain absent] → Install isolated project tooling; ignore it in Git.

## Migration Plan

No existing Rust users or stored data. Rollback removes the new crate; later cycles consume its public API.
