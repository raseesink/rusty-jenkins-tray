# Selected job polling review

Reviewed the implementation in `c6b8090` against the proposal, design and four requirements: selection/source integration, honest stale state, scheduling/coalescing and cooperative lifecycle behavior.

No production defect was found. The review identified two verification gaps despite full structural coverage:

- All previous worker HTTP fixtures used one controller. Added a two-controller fixture with identical relative job paths and different exact Basic authorization values. One controller fails with 503 while the other succeeds; credentials and results stay associated with their own controller.
- Selection reconciliation had no explicit label/endpoint relocation check. Added a state test showing updated hierarchical labels retain history at the same URL, while relocation to another controller/context fetches the new destination without inheriting the previous endpoint's snapshot or success timestamp.

Inspected stop checks before/after reads and publication, staged rollback, completion-relative timing, the single-thread batch boundary, latest pending selection handling and request-ID consumer ownership. Cancellation cannot preempt a blocking operation. Dropping an event receiver is detected at the next publication. These limits are documented in `docs/polling.md`; native desktop event wiring is still pending.

Validation after the added tests: 67 default tests pass; formatting, Clippy with warnings denied and strict OpenSpec validation pass. Coverage remains 1104/1104 regions, 77/77 functions and 695/695 lines (100% each), with no project-source exclusions. Windows runtime and live-controller behavior were not exercised.
