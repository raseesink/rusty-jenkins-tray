## Context

See proposal.md. The bounded synchronous update client already authenticates exact metadata bytes. Desktop::tick owns nonblocking joins for build/login work; About is the support/version page. The native adapter uses an isolated fixture branch for smoke.

## Goals / Non-Goals

**Goals:** One owned worker per check, deterministic clock-driven scheduling and safe publisher-unconfigured builds.

**Non-Goals:** Publisher provisioning, trust rotation/revocation, downloads/cache/installers, OS signing, update preference persistence or new Jenkins behavior.

## Decisions

- Add release::service with a CheckSource boundary and an HTTPS source that constructs its dedicated transport on the check thread. This avoids blocking the event thread on TLS/client initialization. Fake sources provide controlled completion/cancellation/panics; real TLS tests verify the adapter reaches existing transport authentication.
- Use an optional single JoinHandle, cancellation AtomicBool and monotonic elapsed durations supplied by tick. Observe finished work before scheduling; completion observed at T schedules T+3600s. Manual acceptance clears the previous outcome; busy requests return explicitly without queueing. Thread Builder::spawn errors and joins map to a fixed worker failure.
- Service state separates unavailable/configuration/idle/checking/current/available/error/stopped. Retain VerifiedRelease privately and expose only its validated version for UI; validate publication/expiry on every tick. UTC is used only for metadata freshness, never scheduling. Stop cancels and suppresses result adoption; normal desktop quit waits responsively before join.
- Read RJT_UPDATE_MANIFEST_URL, RJT_UPDATE_SIGNATURE_URL and RJT_UPDATE_PUBLIC_KEY_HEX via option_env! at compile time only. All absent means unconfigured; otherwise all must validate, including rejecting weak public keys. Native target selection checks OS and architecture. Publish no fixture root or guessed upstream endpoint. Build-time configuration pins trust to the executable rather than editable downloaded data. Additional TLS roots/DNS overrides are available only through the existing trusted API for fixtures.
- Native normal startup attaches the packaged service; fixture smoke keeps its disabled default. Main toolbar requests are deferred until page navigation and quit have been resolved; About provides state and manual checks without changing configuration or build-health policy. An accepted toolbar check opens About so its outcome is immediately visible.

## Risks / Trade-offs

- Publisher identity is not yet supplied → show explicit unconfigured state, document exact release build inputs; do not pretend update parity is publicly deployed.
- Blocking I/O is not interruptible immediately → reuse bounded ten-second transport and cooperative cancellation; hold shutdown open without blocking the event loop.
- Suspended event loop observes completion late → the hourly interval begins when tick observes completion; no burst of missed checks.
- Wall-clock errors invalidate signed offers → show freshness failure and allow manual retry; do not treat failure as up to date.

## Migration Plan

No configuration migration. Existing builds remain unconfigured until release inputs are provided. Revert service wiring to roll back without changing settings.
