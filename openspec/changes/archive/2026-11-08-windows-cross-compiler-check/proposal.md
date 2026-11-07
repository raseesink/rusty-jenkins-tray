## Why

The Windows renderer change has only run on macOS: its full Windows cross-check stops before project type checking because AWS-LC cannot find a MinGW C compiler. A pinned workspace-local compiler can remove that gap without exporting source or claiming actual Windows runtime success.

## What Changes

- Verify and unpack the upstream llvm-mingw 20261104 universal macOS toolchain into ignored workspace tooling, without system installation or global environment changes.
- Run the actual project's locked Windows GNU all-targets check and strict Clippy, retaining exact compiler, source revision, commands and results.
- Provide a small documented local check command that requires the explicit compiler directory and never downloads or exports source automatically.
- Review any actual compiler findings within the existing Windows compatibility scope; retain MSVC/native/coverage/package execution as separate pending gates.

## Capabilities

### New Capabilities

None. This is local compilation tooling and evidence; skip_specs is intentional.

### Modified Capabilities

None. Application behavior, renderer policy, native smoke masks and production coverage requirements are unchanged.

## Impact

Ignored toolchain/cache, a cross-check shell command, verification documentation and OpenSpec tasks. No GitHub source push, driver installation, OS preference changes, signing/trust provisioning or claim that cross-compilation proves Windows support.
