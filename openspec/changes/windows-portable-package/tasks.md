## 1. Portable builder

- [x] 1.1 Write failing tests for valid/malformed PE headers, architecture/subsystem/DLL/entry validation, exact archive entries/hash/bytes and reproducibility; implement validated ZIP construction until they pass.
- [x] 1.2 Write failing file/CLI tests for existing and raced destinations, symlinks, staging/write/sync/publication failure cleanup and redacted exit/help behavior; implement exclusive publication until they pass.

## 2. Windows delivery gate

- [x] 2.1 Configure static-CRT Windows release build, package/extract/digest verification, bounded extracted native smoke and conditional upload; inspect workflow/script contracts and validate syntax where local tooling permits.
- [x] 2.2 Document packaging/launch instructions and verify that all runtime claims distinguish local fixture evidence from an observed Windows run.

## 3. Verification and completion

- [x] 3.1 Pass formatting, strict Clippy, full tests, 100% production line/function/region coverage and existing macOS native smoke without source exclusions.
- [x] 3.2 Review PE validation/publication/archive/CI behavior, fix issues with regression evidence and commit review results.
- [ ] 3.3 Verify scenarios, sync/archive specifications, commit and reassess remaining Windows verification and parity work.
