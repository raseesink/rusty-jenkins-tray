## Context

See proposal.md for motivation. `run_with_directory` obtains a canonical settings identity and an OS ownership guard before preparing services. The existing `Journal` is intentionally memory-only. Existing tests inject native window launch and exercise real temporary settings files.

## Goals / Non-Goals

**Goals:** Durable lifecycle evidence under the existing per-settings ownership guard; bounded allocation; failure isolation; portable file operations tested on macOS and in configured Windows CI.

**Non-Goals:** Global panic hooks, stack traces, telemetry, automatic clipboard inclusion, crash-cause attribution, per-job logs and pre-ownership launch errors.

## Decisions

- New `diagnostics::startup` module, separate from session report. Fixed enum tokens serialized as newline-delimited ASCII; strict parsing rejects unknown content. Unlike arbitrary logger strings this makes privacy enforceable by construction.
- Sidecar uses the canonical settings filename plus `.startup-journal`. The existing guard serializes cooperating sessions; duplicates return before touching history. Smoke runs remain isolated from real settings. Reserve `.startup-journal` settings suffixes after resolution to prevent independent ownership namespaces from overlapping a journal writer.
- Keep 64 entries, bounded 4097-byte read, 4096-byte maximum accepted input. Invalid history resets rather than echoing any bytes. Atomic replacement uses existing `atomicwrites`; symlinks/directories are rejected before reading or replacement.
- Persist startup immediately, services ready after preparation, terminal event after window return. A last startup/ready token implies incomplete prior session. No Drop-based success event: unwinding or forced termination must leave incomplete evidence.
- Storage returns I/O errors to a small nonfatal adapter that emits a fixed warning. Continue without persistence after initialization failure. Writes are limited to lifecycle transitions rather than the refresh loop.

## Risks / Trade-offs

- Filesystem stalls can delay startup/shutdown; small bounded local operations reduce work but cannot promise latency on remote or broken filesystems.
- Abrupt termination or power loss may precede durable writes; evidence is best effort, never a crash detector.
- Local users can edit/delete the file; it is diagnostic evidence, not an audit/security log. Adversarial concurrent filesystem replacement is outside the cooperating-process guard.
- No timestamps or metadata in persisted records minimizes privacy surface; current package metadata remains available in About.

## Migration Plan

No settings migration. First admitted launch creates the sidecar; deleting it clears history. Rollback ignores the file. Existing clipboard report and session spec remain unchanged.
