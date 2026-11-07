# Scoped permission acceptance review

Executed on macOS arm64 with Jenkins 2.580.2, Temurin 25.0.5+8 and the
17 exact verified plugin archives in `tests/fixtures/jenkins-permissions.json`,
including Matrix Authorization 3.3. The original sixteen hierarchy pins remain
unchanged. Default preflight tests start no controller and download nothing.

The synthetic administrator sees all ten independently named leaves, the reader
sees two and the builder sees one. Anonymous discovery returns 403; a hidden
direct read returns 404. Read-only submission returns 403 without a completed or
queued build; the builder's one submission is observed as successful build #1.
Saved/reloaded selected-only production polling retains the raw snapshot and
last-success time after real permission revocation. The acknowledged tray becomes
indeterminate without false notifications. Restored access recovers build #1
without replay, a settings rewrite or a fabricated event.

Review tightened evidence beyond inventory counts: assert the independent exact
administrator set, absence of a queued job after denial/recovery, and continued
administrator/builder access during reader-only revocation. An initial new
expectation used `rjt-long`; the existing job is `rjt-running`, and that test
expectation was corrected. No production defect was demonstrated or changed.
The fixed control only accepts revoke/restore, replaces one fixed job property
under SYSTEM, saves before acknowledgement and fails closed for unexpected input.
The inherited bounded polling and process ownership clean up listener/home;
the separate core profile also re-proves active-build unwind/process-group cleanup.
Tokens remain temporary and are never included in retained stage output.

TDD evidence predating this continuation is `/tmp/permission-live-red.log`;
the final real core/hierarchy/permission and default preflight run is
`/tmp/permission-live-reviewed.log` (8 passed). Formatting, strict all-target and
all-feature Clippy, and strict OpenSpec validation pass. The full clean coverage
gate passed 483 executions including four explicit macOS native smoke executions:
**8,119/8,119 lines, 851/851 functions, 12,366/12,366 regions (100% each)**,
without production exclusions (`/tmp/permission-live-coverage.log`). The review
changes only test assertions and were subsequently exercised against all real
profiles. Branch coverage is not measured.

Manual CI provisions the permission superset, while each profile stages only its
own allowlist. Windows commands and CI are configured but have not executed on a
Windows host. This establishes one real permission scheme and fixture-seeded
plugin API behavior; it does not establish SSO/LDAP, broader versions, remote SCM
scanning/checkout, positive native notification presentation, login sessions or
signed public delivery. Claim integration remains excluded.
