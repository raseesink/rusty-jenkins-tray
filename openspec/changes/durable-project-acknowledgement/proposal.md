## Why

The original stores project acknowledgement in configuration, but the Rust desktop loses it at restart. Users need a durable way to silence a known project while still seeing monitoring failures.

## What Changes

- Save acknowledgement with each selected project; absent fields default to false.
- Persist desktop project acknowledgement and clearing before changing effective tray policy. Show saved state and redacted save failures.
- Restore suppression before the first poll, preserve it through subsequent builds and endpoint/label edits, and remove it on deselection or controller removal.
- Keep build acknowledgement temporary and retain raw snapshots, errors and cancellation visibility.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `project-configuration`: validated optional project acknowledgement and atomic lifecycle persistence.
- `build-notification-policy`: durable desktop project acknowledgement, explicit saved-state feedback and failure handling.

## Impact

Configuration schema, notification policy hydration, desktop monitor actions, settings writer, regression tests and documentation. No new dependency, Jenkins write, vault operation or network request. Legacy acknowledgement restoration remains a separate opt-in import feature; current imports continue to discard those flags and report that fact. Claim plugin integration remains excluded.
