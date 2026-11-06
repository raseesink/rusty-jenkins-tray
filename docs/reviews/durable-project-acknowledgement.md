# Durable project acknowledgement review

Scope: configuration, notification policy hydration, desktop actions and feedback,
import wording, and regression coverage. Claim integration remains excluded.

## Behaviour and evidence

- Configuration tests cover version-one/two absent defaults, strict boolean
  validation, restart, controller isolation, relocation/name edits, deselect and
  reselect, clear/remove, and rejected transactions preserving bytes and state.
- Settings import lifecycle test proves suspended writers reject acknowledgement.
- Desktop restart and storage-failure tests prove save-before-apply, no refresh,
  retry and clear. Stale cards retain a saved cue and an accessible clear action.
- Notification policy tests prove restoration preserves history and temporary build
  acknowledgement, survives later builds, and never hides stale/cancelled reports.
- A gated alert-worker test proves a failed save retains queued alerts and a
  successful save invalidates them, using a FIFO management barrier.
- Native macOS light/dark fixture captures are retained in
  `docs/screenshots/durable-acknowledgement-{light,dark}.png`; both were inspected.
  The fixture uses an isolated temporary settings store and synthetic reports.

## Review finding and correction

Clearing a temporary build acknowledgement initially went through the new saved
project action, unnecessarily requiring writable storage. The clear button now
clears temporary build policy locally when no saved project acknowledgement
exists. A widget regression makes storage unavailable, verifies a failed project
save preserves build acknowledgement, and then clears that temporary state
without a write or refresh.

The policy and saved state remain separate deliberately: only successful saves
replace effective project policy, and restoration does not reset build history.
Raw observations and cancellation visibility remain unchanged. Import continues
to discard legacy acknowledgement flags and explicitly says so.

## Verification

Focused configuration, notification-policy, desktop lifecycle, stale-clear,
temporary-build and gated-alert regressions pass. Strict Clippy passes.
The full all-target/all-feature suite and native smoke checks pass. The final
aggregate coverage report, after adding the noncanonical-identity rejection
regression, reports **100% lines (8,012), functions (840), and regions (12,194)**,
with no production exclusions. Formatting and strict Clippy pass. Logs are at
`/tmp/durable-ack-coverage-verified.log`, `/tmp/durable-ack-identity-cov.log` and
`/tmp/durable-ack-coverage-report.log` for this workspace session.

The decoder rejects acknowledged paths whose normalized identity differs from
the stored relative key, rather than silently dropping saved suppression; the
semantic regression also verifies source bytes remain unchanged.

This is macOS-host production-source coverage; it is not Windows execution proof.
Windows runtime, live Jenkins effects and signed public delivery remain separate
roadmap work.
