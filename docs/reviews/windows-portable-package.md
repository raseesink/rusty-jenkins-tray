# Windows portable package review

> **Hosted CI retired (2026-11-26).** The push/pull-request `Rust quality` workflow was removed to avoid GitHub Actions minutes. Hosted results below are historical evidence at their recorded revisions. The Windows extract/digest/smoke gate now runs in the local release procedure; see `docs/releasing.md`.

Reviewed PE headers/sections and entry backing, fixed archive names and content, read-once input identity, deterministic timestamps/compression, manifest digest, non-replacing publication, writer error redaction and the CI extraction/process lifecycle.

## Findings and fixes

- PowerShell Compare-Object defaults to case-insensitive matching, allowing `Readme.txt` in place of the exact `README.txt` contract. A failing verifier regression reproduced acceptance; `-CaseSensitive` now rejects it before extraction or startup.
- ZIP writer destruction can report underlying I/O failures independently of the returned error. The builder strips private error payloads at the writer boundary, and tests cover write/flush/seek errors as well as header, compressed-data and central-directory failures. Dependency diagnostics contain only redacted error kinds.
- Offset bounds now use saturating arithmetic before existing file/header range checks. Added malformed section-name, section/image range, GUI/CUI/unsupported-subsystem and non-executable-entry tests, plus actual publication preflight and cleanup cases.
- Added eleven PowerShell verifier contract cases, including changed entry casing, corrupted ZIP, wrong identity/digest/bytes, stale captures, process failure/timeout and missing captures. They use a simulated process and verify disposal, timeout termination and extraction cleanup; they do not execute Windows code. CI runs these before packaging.

## Verification

All three delta requirements and four scenarios have implementation and test/configuration evidence. `tests/windows_package.rs` verifies PE rejection, exact three-file ZIP contents, byte/hash identity, independent settings isolation, reproducibility, CLI exit/help/redaction, symlink preservation and real filesystem failure. `tests/support/windows_package.rs` injects competing writers and staging/write/sync/publication failures and covers late archive errors. The workflow builds static-CRT x64 MSVC release output, invokes the packager, verifies/extracts that artifact and runs bounded native smoke before uploading. Both PowerShell files parse, the verifier contract suite passes locally under PowerShell 7.6.9, and workflow YAML parses. A generated CLI fixture ZIP also passes independent Python ZIP/CRC/digest and system unzip checks.

Formatting, strict Clippy and strict OpenSpec change validation pass. The final clean Rust run passes 227 default tests plus three explicit macOS native smoke executions: 230 total. Measured macOS production coverage is 5993/5993 regions, 439/439 functions and 4057/4057 lines (100% each), including the packaging CLI and native adapters, without project-source exclusions. Branch coverage is not measured.

## Limits

No Windows host or Git remote is connected. The local Windows GNU cross-check stops in aws-lc-sys because MinGW GCC is missing. No Windows executable has been built or run here; structural PE fixtures, simulated processes and configured CI do not prove Windows runtime. Actual Windows artifact production/extracted smoke, native vault/alert behavior, live Jenkins, trusted release signing and installer delivery remain open in the roadmap. There are no unresolved findings within the packaging-command and CI-configuration scope.
