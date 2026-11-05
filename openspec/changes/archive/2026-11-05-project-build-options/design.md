## Context

See proposal.md. CredentialVault stores controller credentials with case-preserving hashed account identities. CredentialWorker already serializes mutations, suppresses obsolete inspections and drains accepted work after stop. BuildActions captures JobKey and performs one background trigger; anonymous trigger obtains a crumb/cookie. The original AuthenticationTokenForm edits project token/cause, and JenkinsService puts them in URL query parameters.

## Goals / Non-Goals

**Goals:** Full card editor -> isolated native vault -> background POST path, preserving existing controller auth and lifecycle guarantees.

**Non-Goals:** Parameter discovery/forms, remote job mutation, plugin-specific auth, copying options on URL edits or implying Windows/live-controller verification.

## Decisions

- Add BuildOptions under credentials with zeroizing strings, redacted Debug and no public Serialize. Use a strict private version-one payload. Combined 1024-byte limit keeps escaped JSON within Windows generic credential blob bounds. Allow token-only and cause-only; empty values omitted. Reject controls and nonempty whitespace-only fields.
- Hash a canonical encoded pair of normalized controller and relative path in a new service namespace. Keep both components to avoid merging controllers that happen to produce the same absolute job URL. Saved fields are retained until explicit Forget, including after monitoring removal/endpoint relocation, as with controller credentials.
- Generalize CredentialBackend/Command/Worker over their payload with Credentials defaults, reusing the proven FIFO/inspection/stop protocol. Implement a BuildOptions backend for the same vault. A separate BuildOptions editor retains presence only, captured target and zeroizing drafts; Save replaces both values, never merges with a hidden token.
- Keep the editor/worker inside BuildActions so native preparation can attach it without another application service tuple. Poll it on hidden ticks, stop/join it with build work, and prevent build/target changes while a mutation is pending. Close/hide/navigation clears drafts and undo state but does not cancel accepted storage work. Removed rows close their editor without deleting stored fields.
- Add trigger_build_with_options while retaining trigger_build for existing clients. Send token/cause in form body; keep delay query, no redirects/retries and existing Basic-token versus anonymous crumb behavior. Resolve options before preparing a client/network request, so option load failure cannot dispatch a partial request.

## Risks / Trade-offs

- [Controller or job relocation leaves old options] -> no copying/deletion; explain exact-address retention and explicit Forget.
- [Saved token accidentally cleared when editing cause] -> explain replacement of both fields, never prefill secrets.
- [OS store or HTTP library copies sensitive data] -> zeroize owned drafts/payloads and redact Debug/errors; do not claim control of internal OS/library copies.
- [Concurrent metadata edit/build] -> block new submission while metadata mutation is pending; already accepted builds keep captured identity and resolve once, without retries.

## Migration Plan

No JSON migration or controller-credential change. New native entries use a distinct namespace; rollback leaves them inert, and Forget removes only the selected target's entry.
