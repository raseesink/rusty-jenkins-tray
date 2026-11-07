# Desktop verified update download review

About now offers an explicit archive destination and Download verified archive
action for authenticated releases. DownloadService captures immutable verified
metadata and an absolute .zip destination, owns one worker and cancellation token,
and uses the existing HTTPS/staging implementation. It never extracts or installs.
Metadata checks remain independent, and unconfigured builds have no implicit feed.

TDD evidence: `/tmp/download-worker-red.log` records the missing worker API;
`/tmp/download-desktop-red.log` records missing desktop controls/lifecycle APIs.
Gated worker tests verify one admission, actual background-thread execution,
capture, busy/stopped rejection, fresh cancellation tokens, successful publication
after late cancellation, stop suppression, panic/start failure and Drop joining.
Their gates have finite waits so a failed assertion cannot indefinitely hang the
test process. Real ephemeral TLS tests publish matching bytes, reject corrupt
data, preserve existing output and verify clock/configuration failures.

Desktop tests exercise real keyboard and accessibility actions in both themes at
the minimum 640x420 window size. Draft changes and replacement/cleared metadata
do not retarget accepted work; About, Hide and Cancel refresh do not cancel it.
Pending/cancelling/saved/failed feedback stays local, excludes backend text and
never adds destination paths to the support report. Quit signals cancellation,
rejects new admission and waits responsively before joining; late results cannot
restore a stopped service. Native preview `docs/screenshots/verified-update-download.png`
was rendered from synthetic metadata with no user state, vault, publisher or
download access. Its temporary example was removed after capture and clean Quit.

Review reproduced a real same-frame navigation defect: simultaneous Back and
Download started work after leaving About. `/tmp/download-review-red.log` records
the failing regression (one unintended transfer). About now returns immediately
when Back activates, suppressing departing actions. The regression and all other
focused tests pass (`/tmp/download-review-green.log`). The spec retains that case.

The review also checked signed freshness through publication, absolute/bounded
path admission, no replacing writes, independent captured target, cancellation
slot retention and truthful publication races. A cancellation request cannot undo
an already published file; success remains saved after late cancellation, and
shutdown documentation explicitly allows a completed archive to remain. Worker
failure advises checking the captured destination before retrying.

Final clean full gate: **491 passing executions**, including four actual macOS
native smoke executions. Production coverage is **8,316/8,316 lines,
878/878 functions, 12,636/12,636 regions (100% each)** without exclusions
(`/tmp/download-reviewed-coverage.log`). Formatting, strict all-target/all-feature
Clippy and strict OpenSpec validation pass. Branch coverage is not measured.

Executed platform: macOS arm64. Windows remains configured in CI but unexecuted;
there is no Git remote or Windows host here. A real publisher feed/key, archive/OS
publisher verification, installation, release signing/notarization and public
distribution remain open. This feature establishes explicit verified byte saving,
not those delivery outcomes.
