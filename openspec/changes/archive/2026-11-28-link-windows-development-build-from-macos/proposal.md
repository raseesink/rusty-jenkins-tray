## Why

The macOS Windows source check can compile the desktop and tests but the GCC-flavored Rust target cannot link with the installed LLVM-only toolchain. A separate link check can catch unresolved Windows dependencies and produce development executables before a native acceptance run.

## What Changes

- Add an explicit Windows development link mode to the existing macOS check.
- Build the app and link the Windows test executables with the matching LLVM-based Rust target and existing toolchain.

## Capabilities

### New Capabilities

- `windows-development-cross-link` covers local Windows development linking with llvm-mingw.

## Impact

The local cross-check script, its portable contract tests and Windows validation documentation. The Windows release and native coverage gate still runs on MSVC.
