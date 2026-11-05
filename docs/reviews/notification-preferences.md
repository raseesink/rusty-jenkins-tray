# Notification preferences review

Reviewed implementation `ca4aef5` against all four preference/activity requirements and the updated configuration contract. Inspected strict version dispatch, legacy defaults/read-only opening, required version-two fields and serialized event IDs, atomic preference publication, master/per-kind filtering, accepted-revision handling, history advancement, acknowledgement silence, retention order/capacity and activity rendering within the existing scroll area. Inspected both retained real fixture-window captures.

No production defect was found. Added two review tests that strengthen behavior beyond structural coverage:

- A rejected transaction after modifying a version-one document's preference candidate leaves both the original bytes and default in-memory preferences intact, without prematurely upgrading the file.
- At the supported 640×420 minimum size, actual preference controls can be scrolled into view. Clicking the master switch updates the desktop policy without a network refresh, suppresses a completion, and re-enabling does not replay it. A later event is reachable in Recent activity after returning to the monitor.

Validation: 139 default tests and the separately invoked macOS native desktop smoke pass. Clean combined shipping-source coverage remains 3804/3804 regions, 270/270 functions and 2560/2560 lines (100% each), without source exclusions. Formatting, Clippy with warnings denied and strict OpenSpec validation pass. Branch coverage, Windows execution and live Jenkins remain unverified.

Next priority is native alert/sound delivery with correct application identity and permission handling. The in-app log and persisted policy are ready to feed that adapter, but do not establish native delivery. General preferences, fuller job details/actions, legacy import, startup/update handling, Windows runtime proof and signed packaging remain part of the overall reimplementation.
