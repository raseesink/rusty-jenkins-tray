# Desktop queue cancellation review

Reviewed queue eligibility, source authentication, confirmation lifetime, worker admission, operation feedback and shutdown against the change artifacts and existing controller cancellation contract.

## Finding and correction

A rejected abort attempt cleared an existing valid queue confirmation before checking abort eligibility. The new `rejected_abort_does_not_discard_an_eligible_queue_confirmation` test reproduced the disappearing prompt before the fix. Abort now validates and captures its target before clearing the alternate prompt, matching queue cancellation's successful-open behavior. The spec includes the rejected-alternate-action scenario.

Both prompts now explicitly prioritize dismissal over dispatch, and redundant alternate-prompt clearing was removed. The same-frame dismissal regression covers Cancel/Keep queued and window close alongside Confirm for both prompt types. That test already passed before the ordering clarification; it is not claimed as a reproduced runtime failure. Existing same-frame Settings/Hide/Quit tests also pass.

## Evidence

- Queue target tests reject missing/null/zero/unsupported IDs, missing jobs/snapshots, cancelled reports and read errors. Exact large supported integers, independent stuck/result state and simultaneous running/queued observations remain eligible.
- Worker tests verify the captured job/controller/ID and operation, shared busy/stopped/selection guards, completion despite selection/removal/shutdown changes and redacted worker panic. The queue backend's abort implementation panics, detecting accidental fallback to numbered abort.
- Loopback source tests verify the actual controller cancellation endpoint, current controller credentials, vault failure before networking, independence from corrupt project build options and typed HTTP failures. The earlier client tests retain one-shot HTTP/CSRF/redirect/timeout coverage.
- Actual widgets verify keyboard and mouse activation, stale/changing IDs, failed monitoring, unsupported IDs, abort/queue prompt replacement, dismissal, durable removal, long-identity scrolling and responsive pending work through Quit. Progress/results retain the captured queue ID despite newer observations; 404 feedback does not claim success, and acknowledgement requests a fresh monitoring revision without altering raw observations.
- The inspected native fixture window in `docs/screenshots/queue-cancellation-confirmation.png` shows the exact target, distinct confirmation/dismissal controls and running/queued independence. The temporary preview used fixture services only and was removed.

The final clean full coverage gate passes 283 executions, including three explicit macOS native smoke executions. Production coverage is 7235/7235 regions, 520/520 functions and 4796/4796 lines (100% each), without source exclusions. Formatting, strict all-target/all-feature Clippy and strict change validation pass. Branch coverage is not measured.

No unresolved findings remain for this cycle. Real Jenkins cancellation and Windows runtime/native-vault behavior remain unverified. Native smoke uses fixture reads and has no write source; no user settings, credentials or external controller were accessed by the preview.
