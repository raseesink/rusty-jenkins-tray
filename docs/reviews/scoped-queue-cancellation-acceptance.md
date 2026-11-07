# Scoped queue cancellation acceptance review

Executed on macOS arm64 with Jenkins 2.580.2, Temurin 25.0.5+8 and the existing
verified seventeen-plugin permission profile (Matrix Authorization 3.3).
No role grants, plugins, runtime dependencies or application source changed.

The administrator deliberately submits the nonexistent-label fixture job.
Production reader snapshots capture the positive queue ID. Reader cancellation
without Cancel permission returns 422; the builder, unable to read the job,
receives 404. An independent administrator snapshot after each denial retains the
exact ID and no last build. Authorized cancellation acknowledges 204, followed
by bounded observed absence without a completed build.

TDD: `/tmp/scoped-queue-red.log` records the missing helper compile failure.
The first live run disproved the planned retired-ID 404 assumption: Jenkins
returns 500 for an already cancelled item still present in its left-item cache.
The pinned Queue.java source confirms getItem consults that cache and a repeated
removal fails. Planning/test expectations now explicitly preserve that 500;
the application already handled it honestly. No error was converted to success,
no automatic retry was introduced, and no production correction was required.

Review found that testing a retired ID against an empty queue did not establish
protection of replacement work. The added real regression deliberately submits a
new item for the same job, independently observes a different ID, submits only
the old ID, and proves the new item remains queued with no completed build. It
then cancels the replacement explicitly and observes absence for cleanup.
The fixed success stages retain no token, response body or queue identifier.
Existing owner Drop and core active-child unwind cleanup remain exercised.

`/tmp/scoped-queue-reviewed.log`: all eight default/explicit live tests pass,
including core, hierarchy, permissions and replacement protection. Formatting,
strict all-target/all-feature Clippy and strict OpenSpec validation pass.
`/tmp/scoped-queue-coverage.log`: the complete suite and four native macOS smoke
executions pass; production coverage remains **8,119/8,119 lines,
851/851 functions, 12,366/12,366 regions (100% each)**, without exclusions.
Only test assertions changed after that clean gate and all real profiles were
subsequently rerun. Branch coverage is not measured.

The existing manual workflow invokes this extended permission test automatically
when explicitly dispatched. No Windows runner has executed it. Status codes are
evidence for this pinned controller, not a compatibility promise for every
Jenkins version. SCM scanning/checkout, other authorization schemes, native
notification/login interaction and signed public distribution remain open.
