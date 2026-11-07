## Context

See proposal.md. UpdateService retains VerifiedRelease privately and invalidates offers in tick. UpdateClient::download already implements bounded isolated HTTPS plus publish_artifact. Desktop owns and joins its check/build/alert/login workers. About uses a scrolling page with accessible egui widgets. Native file dialogs are not an existing dependency; import already uses an explicit path field.

## Goals / Non-Goals

**Goals:** Connect authenticated offers to a real explicit save action without event-thread I/O, implicit transfers or retargeting.

**Non-Goals:** Publisher provisioning, installation, package parsing or OS signing. Byte publication alone cannot certify those properties.

## Decisions

- Use a dedicated DownloadService, retaining one JoinHandle, cancellation token and captured version/path. A new check can continue independently; copying authenticated metadata preserves its invariants without constructing unverified offers.
- Expose a read-only current offer from UpdateService. Clone VerifiedRelease at transfer admission; never derive download metadata from UI text. Production DownloadSource uses UpdateClient with a 120-second budget and current Unix clock; trusted test options permit local TLS roots/DNS and deterministic time, like the existing check adapter.
- Require an absolute .zip destination, bounded path text and no NUL. Filesystem checks and publication stay on the worker. Relative destinations are rejected rather than depending on process working directory. Paths are local feedback and excluded from support diagnostics.
- About retains a local destination draft and shows captured version/path separately from that editable draft. Download, Cancel download, success and fixed errors remain visible in the existing scroll area. No native dialog dependency is added.
- Cancellation retains the slot until join. Preserve actual successful publication after late cancellation. Stop suppresses late presentation and Drop always joins; document that already published files can remain. Avoid pretending an atomic file publication can be rolled back by cancellation.
- Introduce trusted source/spawn boundaries mirroring UpdateService to test bounded work, panic/start failure and cancellation without exhausting resources. Production always uses named worker threads and the real transport.

## Risks / Trade-offs

- Offer changes while downloading → immutable capture, independent lifecycle and signed freshness rechecked through publication.
- Cancellation/publication race → preserve actual result and explain cooperative cancellation without deleting published data.
- Existing destination or destination race → reuse private staging and non-replacing publication.
- Blocking syscall → worker keeps event loop responsive; cancellation is observed between operations, not a hard filesystem deadline.

## Migration Plan

No settings migration. Unconfigured builds cannot offer a release, so no transfer begins. Revert the UI/service integration to restore checks-only behavior; public delivery still requires publisher configuration and OS distribution work.
