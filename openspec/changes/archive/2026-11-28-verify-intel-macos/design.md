## Context

The app accepts arm64 and x86_64 macOS Mach-O binaries and can select updates for either architecture. The default coverage invocation executes the build for the current host.

## Goals / Non-Goals

Exercise the Intel executable and existing signed-bundle contract through real macOS APIs. Record which host and translation environment ran the tests. Physical Intel hardware and public publisher signing have separate evidence requirements.

## Decisions

- Reuse the current macOS coverage commands with an explicit Intel target. Put the target's build, profile and report output in a dedicated area.
- Use the existing fixture-only desktop, bundle and alert probes and the same production source coverage thresholds.
- Preserve the no-argument gate. Require the Intel target to be installed and make the Rosetta prerequisite explicit.

## Risks / Trade-offs

Rosetta tests x86_64 application execution on Apple silicon and the host OS version. Hardware-specific Intel and older macOS behavior need their own runtime evidence.
