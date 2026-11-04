## Why

The Rust reimplementation needs a consistent status contract before connecting Jenkins, the tray, and the desktop UI. The original computes the worst monitored build result and independently tracks active builds.

## What Changes

- Introduce a platform-independent Rust status library with Jenkins result parsing, severity ordering, and aggregate tray state.
- Preserve the original ordering: unknown, disabled, aborted, successful, indeterminate, unstable, failed.
- Establish TDD and a 100% line/function/region coverage gate, with macOS and Windows CI.
- Record the full reimplementation roadmap, including a modern server-grouped UI and native tray integration.

## Capabilities

### New Capabilities
- `build-status`: Interpret Jenkins results and compute worst status plus independent activity flags across monitored jobs.

### Modified Capabilities

None.

## Impact

Adds the first Rust crate and CI checks. No Jenkins network requests or desktop shell in this increment; those remain required subsequent cycles.
