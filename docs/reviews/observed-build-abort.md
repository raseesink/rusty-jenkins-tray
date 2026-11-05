# Observed numbered build abort review

Reviewed the original lastBuild/stop action, Jenkins stop semantics, observed-target eligibility, controller authentication/CSRF, redirect acknowledgement, shared action admission and operation identity, confirmation dismissal and responsive shutdown.

## Findings and fixes

- A redirect with multiple Location headers could be acknowledged using only its first value. A failing loopback regression reproduced this for 302/303, including conflicting and duplicate values. Abort now requires exactly one expected Location header and follows none.
- A cached running snapshot remained eligible after the monitoring worker failed. A failing session regression reproduced it. Desktop eligibility and confirmation now also require a healthy monitoring service, so stale cached data cannot dispatch after a known worker failure.
- Added session coverage for startup without a report, service disappearance, long-identity scrolling at minimum window size, durable deselection, same-frame navigation/hide/Quit dismissal, and accepted/error feedback naming the original build after a newer observed build appears. Shared stale-target wording now uses its typed error message.

## Evidence

All three requirements and six scenarios have implementation and regression evidence. `tests/build_abort.rs` verifies explicit positive running numbers, missing/error/cancelled data, immutable target capture, shared Run/Abort admission, selection changes, panic and accepted-work shutdown. `tests/build_trigger_http.rs` verifies exact encoded numbered stop URLs, u64 boundaries, API-token and anonymous crumb/cookie behavior, strict redirect handling with no follow-up, invalid targets/statuses and one-shot uncertain outcomes. Source tests verify controller vault failure before networking and that corrupt Run-build options neither leak into nor block abort.

`tests/desktop_shell.rs` verifies keyboard open/confirm/cancel, no premature dispatch, changed observations retaining the old confirmation number, disabled states, prompt cleanup, one shared action slot, precise pending/result feedback, no fabricated final build state, one refresh after acceptance, no refresh during Quit, failed monitoring and responsive joins. The actual fixture-window capture in `docs/screenshots/build-abort-confirmation.png` shows the compact scrollable confirmation and grouped card actions; its temporary preview source was removed.

Formatting, strict Clippy and strict change validation pass. The final clean suite passes 257 default tests plus three explicit macOS desktop/notification smoke executions (260 total). Measured macOS production coverage is 6930/6930 regions, 503/503 functions and 4611/4611 lines (100% each), without project-source exclusions. Branch coverage is not measured.

## Limits

No real Jenkins abort was performed: HTTP tests use loopback fixtures, and the native preview uses a non-network source. The operation acknowledges a stop request rather than proving interruption completed; Jenkins polling remains authoritative. Client requests use the captured numbered endpoint and never lastBuild, term, kill or queue cancellation. Actual Jenkins/server/plugin behavior and Windows runtime remain unverified. No unresolved findings remain for this cycle.
