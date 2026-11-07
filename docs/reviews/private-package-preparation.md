# Private package preparation review

Review checkpoint: 2026-11-07, Windows checkout, implementation `5a55ec8`.

The extractor consumes the existing authenticated private snapshot through the
same entry validation stream as inspection. Portable path admission precedes sink
creation; tracked directories and create-new files prevent ordinary replacement.
AppleDouble entries are validated but omitted. Files use bounded writes, normalized
Unix modes and synchronization. The owner is returned only after archive identity
and final control validation. No native publisher approval or installation occurs.

Reader declaration and explicit drop close the snapshot before extractor cleanup;
the active output field precedes temporary directory ownership for unwinding.
Existing fault tests exercise each storage-operation failure and unwind, expiry,
cancellation, late identity rejection and source preservation. These conclusions
are source review, not fresh runtime proof.

The existing macOS native smoke already compares the prepared bundle bytes,
verifies its development signature and launches it. This review adds an explicit
post-launch owner-drop cleanup assertion and a repeated source-preservation check.
The added assertions have not been executed on this Windows host.

## Validation and remaining gates

- `scripts/test-windows-package-verifier.ps1` passed on this Windows host. This
  uses a simulated child process; it does not prove real executable startup.
- `rustc`, `cargo` and `rustup` are unavailable on PATH; the usual user Cargo bin
  directory is absent. Rust formatting, Clippy, tests and measured coverage could
  not run. No 100% coverage result is claimed for this checkpoint.
- macOS codesign/ditto/native smoke requires a macOS host and remains pending.
- This checkout has an origin remote. Older roadmap statements that no remote or
  Windows host exists describe prior environments and should not guide execution.

Keep tasks 2.1 and 2.2 open and do not archive this change until the required
Rust and native gates pass. Next establish the pinned Rust/MSVC build environment
on Windows and run the quality/native/package gates, then run the prepared-bundle
smoke and complete coverage on macOS. Publisher verification and explicit
installation remain subsequent feature work.
