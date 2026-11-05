## Context

See proposal.md for motivation. Existing bundle packaging uses private staging and exclusive publication. The native --smoke path already uses fixture-only state, captures light/dark windows, verifies animation/hide/reopen/shutdown and accepts an output directory. CI runs quality on macOS/Windows but uploads only macOS packages. No remote or Windows host is attached; the GNU cross-check currently stops in aws-lc-sys because MinGW GCC is absent.

## Goals / Non-Goals

**Goals:** Deliver a cross-platform testable Windows archive builder and an executable-artifact CI gate without a second settings identity.

**Non-Goals:** MSI/installers, code signing, self-updates, notification click activation, ARM packages, demonstrating Windows runtime from this macOS host or accepting arbitrary DLL bundles.

## Decisions

- Add package-windows CLI and windows_package library. Read input once, validate those same bytes, then archive/hash them to avoid input replacement races. Extend existing goblin features with pe64; parse headers/sections only rather than imports or debug metadata. Require executable/non-DLL x64 PE32+, Windows GUI/CUI subsystem, bounded section table/data and nonzero entry RVA inside executable file-backed section/image. Structural checks do not establish arbitrary dependency closure or Windows loader acceptance.
- Use zip 9.4 with defaults disabled and only Rust deflate support, fixed entry names, timestamp and compression. Include executable, manifest.json and README.txt under RustyJenkinsTray/. The manifest hashes the input bytes using the existing sha2 crate. No directory walking or user inputs in archive names. This is development packaging, not a signed software trust assertion.
- Stage in a NamedTempFile beside the destination, finalize ZIP, sync_all and persist_noclobber; existing outputs including dangling symlinks must fail. Use small private I/O boundaries to inject write/sync/publication failures without source exclusions. Do not implement a custom ZIP serializer.
- Add Windows-only CI release build for x86_64-pc-windows-msvc with target-specific static CRT flags, then package using the host packager. Verify exact three entries, manifest identity/digest and built/extracted byte equality in PowerShell. Run extracted --smoke from a temporary unrelated working directory using a bounded process wait and capture existence checks before uploading the ZIP. Existing default quality/native-vault/coverage checks remain required. Tests cover portable builder and CLI on macOS; Windows job remains evidence to obtain separately.

## Risks / Trade-offs

- [Unsigned executable prompts or policy blocks] -> label artifact as development; trusted signing/installer is later work.
- [Windows/native dependencies fail despite valid PE headers] -> gate uploaded artifact on actual extracted runtime smoke, document that local fixtures are structural evidence only.
- [Destination races] -> no-clobber publication and tests with injected competing writer; no precheck-only guarantee.
- [Archive corruption or truncation] -> finalize/sync before publication; independent ZIP reader, CRC/exact-byte tests and CI extraction/digest checks.

## Migration Plan

No settings schema or native application identity changes. Rollback removes packaging command/workflow steps; downloaded archives can be deleted without changing saved settings or vault entries. A Windows runner/remote must be connected before recording actual Windows execution.
