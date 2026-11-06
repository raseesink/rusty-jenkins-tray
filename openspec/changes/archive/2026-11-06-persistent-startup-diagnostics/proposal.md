## Why

Startup failures and abrupt termination leave no durable evidence in the current memory-only support journal. The original application retains logs; bounded fixed-category lifecycle records provide useful local evidence without saving Jenkins data or exception text.

## What Changes

- Persist the last 64 lifecycle observations beside each resolved settings file, after exclusive instance ownership is acquired.
- Record startup, services ready, normal completion and returned failure; recognize unfinished previous sessions without asserting a crash cause.
- Bound reads and writes, accept only known records and replace malformed history with a fixed reset observation.
- Keep persistence failures nonfatal, with a fixed stderr warning and documented location, deletion and limitations.
- Preserve the separate memory-only clipboard report.

## Capabilities

### New Capabilities
- `startup-diagnostics`: Bounded, redacted, per-settings durable lifecycle observations.

### Modified Capabilities

None. Session diagnostics remains memory-only.

## Impact

New diagnostic storage module, native launch orchestration, lifecycle/file tests and diagnostic documentation. Uses existing atomicwrites dependency; no network service or telemetry. No changes to settings or credential formats. Argument, bundle and ownership failures before admission, smoke launches, panic stacks, timestamps and individual service errors are outside this cycle.
