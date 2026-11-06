# Persistent startup diagnostics review

Reviewed lifecycle ordering under exclusive instance ownership, bounded input and retention, fixed-token construction, error handling, atomic replacement and privacy boundaries.

## Findings and fixes

1. **Overlapping settings and journal writers.** A separate session could target another session's `.startup-journal` sidecar as its configuration under an independent lock. Reserve that suffix case-insensitively after canonical settings resolution, before configuration access. The regression failed before the fix and now covers direct names, case variants and macOS symlink aliases without changing existing evidence.
2. **Noncanonical history.** `str::lines` accepted CRLF records despite the fixed ASCII format. Split on LF explicitly; CRLF, blank lines, invalid UTF-8, unknown/private content, missing final newline, excessive records and oversized input reset without echoing bytes.
3. **Unverified file-read failures.** Added injected open/read failures through the same startup storage path used by production. Both leave prior evidence unchanged. A dynamic reader boundary exercises those error paths directly without source exclusions or generic-instantiation coverage ambiguity.

## Evidence and limits

Failing tests preceded storage and launch integration, and the filename-collision regression failed before its fix. Targeted storage, lifecycle, ownership, launch-outcome and injected I/O tests pass. Formatting and strict all-target/all-feature clippy pass.

Real macOS native smoke verifies the fixture tray/window lifecycle and background startup/reopen. This does not prove a real Jenkins effect, Windows runtime behavior, or recovery after power loss. Persistent incomplete-session evidence does not attribute a crash. The diagnostic journal deliberately omits pre-ownership failures, panic stacks, timestamps and individual service errors; the clipboard report remains memory-only.

The first sandboxed full gate stopped at a pre-existing loopback bind restriction. Subsequent full gates ran with the network/UI access required by fixtures. The final clean `bash scripts/coverage.sh` run passed all tests, native macOS smoke and the 100% production-source line, function and region thresholds. No source exclusions were added.
