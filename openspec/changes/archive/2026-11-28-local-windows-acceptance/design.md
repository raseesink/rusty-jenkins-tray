## Context

The Windows release script validates an extracted package and publishes when both release assets are available. The cross-check on macOS only compiles Windows source. The earlier hosted Windows job supplied the quality stages that can now run locally.

## Goals / Non-Goals

Exercise the existing production code and owned native fixtures with a local, repeatable evidence layout. Leave GitHub and manual acceptance independent.

## Decisions

Use PowerShell 7 to run the same Rust targets as the existing quality checks and call the existing ZIP verifier. Build, LLVM profile data and reports live in each run's own directory under target. A fresh directory isolates profile data and keeps evidence from earlier runs. Scope Cargo environment changes to the invocation. Run native-only fixtures under the same instrumented target that produced the coverage report.

Record the start commit, target, verified stages and result in the evidence directory. Fail closed on nonzero command exits and run the existing verifier with a fresh captures path. Preserve native failure logs and coverage reports when the gate fails. Contract fixtures will run the exact PowerShell orchestration against controlled tools without needing to launch a Windows executable on macOS.

## Risks / Trade-offs

Cleanliness and freshness checks anchor the evidence to the source revision and avoid overwriting test output. An interactive session still needs working graphics and audio. Actual Windows execution remains the evidence for those prerequisites.

## Migration Plan

Keep the current release and macOS coverage commands. Add the new local acceptance command to the release documentation.
