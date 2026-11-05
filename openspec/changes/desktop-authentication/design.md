## Context

CredentialVault already validates identities and zeroizes owned values; native startup shares its Arc-backed provider with polling/discovery. Settings owns the non-secret ConfigStore and Desktop owns worker revisions and shutdown. The original EditServerForm exposes authentication alongside server details. See proposal.md for motivation.

## Goals / Non-Goals

Provide complete authenticated setup and explicit forget controls for saved controllers. Avoid a cross-store transaction: server edits retain address-scoped credentials, with an explicit forget action and lifecycle explanation. No secret prefill/reveal, TLS-verification bypass, credential migration or implicit credential relocation/deletion.

## Decisions

- Add a FIFO credential command worker and injected backend boundary. Presence results contain only a boolean. Saves own validated Credentials; Forget targets an immutable controller identity. Superseded presence reads can be skipped; accepted mutations must execute in order even after stop or consumer closure. Expose nonblocking stop/is_finished and explicit join.
- Keep the authentication model separate from ControllerSettings storage. It owns empty Zeroizing<String> drafts, presence/error state, latest presence identity and at most one pending mutation. Controller changes clear drafts; identity mutations/removal are blocked during an accepted credential mutation. This prevents an in-flight save from racing server removal.
- Use masked egui TextEdit for the token and clear text-edit undo state each frame for both sensitive fields. The framework may make transient internal copies; do not claim process-wide memory erasure. Never serialize/log the drafts or retrieved credentials, and never prefill stored values.
- Successful save/forget completion triggers project reload and Desktop refresh under a new revision. A stale presence result is ignored. Poll completion even while Settings is hidden. Bind commands to the saved endpoint, independent of URL draft text.
- Add the credential worker to native startup using the existing vault provider. Fixture smoke never attaches a real vault worker. Quit clears drafts, stops all workers and waits responsively until accepted mutations finish before joining. An OS authorization dialog follows native store behavior.
- Explain retention before server removal and endpoint changes. The user can Forget first; a later file failure does not resurrect deleted credentials and is reported independently. Retention also avoids deleting a global endpoint entry that another explicit configuration file may share.

## Risks / Trade-offs

- Native authorization cannot be forcibly interrupted; the event loop stays alive until the OS operation returns.
- UI framework/HTTP/OS libraries can make transient copies beyond application-owned zeroizing buffers. Masking, cleared history and no secret prefill limit retention; no complete memory-erasure claim.
- Separate file and secure-store actions can succeed independently. Explicit actions/outcomes avoid false rollback or atomicity claims.
- Windows native behavior requires actual Windows execution; keep its CI smoke distinct from local macOS evidence.

## Migration Plan

No settings schema changes. Existing native entries appear as presence only. Controllers without an entry continue anonymous reads. Saved-controller credentials can now be managed entirely through Settings.
