# Build notification policy review

Reviewed `a1d583b` against all four requirements and the design. Inspected monotonic build-number history, startup seeding, completion classification, muted-history advancement, selection pruning, acknowledgement eligibility/expiration and the separate raw/effective tray states.

No production defect was found. Added two review tests for behavior not established by the initial structural coverage:

- A completed lastBuild failure emits Regressed even when job color still shows successful/building. Notification classification follows build metadata; raw tray state follows job health/activity. Acknowledgement refuses inconsistent health and becomes eligible once color catches up, without a duplicate completion event.
- A build acknowledgement remains stored across missing build details and read errors, becomes effective again when the same details return, and expires when the same build number receives a different result. Missing/error state stays visible while it cannot be matched safely.

Validation: 77 default tests pass; formatting, Clippy with warnings denied and strict OpenSpec validation pass. Coverage remains 1357/1357 regions, 98/98 functions and 865/865 lines (100% each), without project-source exclusions. This does not establish native notification delivery, live Jenkins behavior or Windows runtime support; those remain pending application verification.

Next priority is the runnable desktop/tray shell: select and prove the cross-platform framework, wire accepted worker revisions into this session policy, and exercise actual window/tray lifecycle before expanding remaining settings/actions/delivery features.
