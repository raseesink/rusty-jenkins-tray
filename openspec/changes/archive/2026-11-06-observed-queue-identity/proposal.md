## Why

The original Cancel queue action needs an observed queue ID, but Rust snapshots currently retain only the stuck flag. Preserve typed queue identity before adding a destructive cancellation command.

## What Changes

- Request and retain optional `queueItem.id` alongside `stuck` in job snapshots.
- Preserve missing/null IDs as absent, retain unsigned integer values exactly, and reject incompatible IDs explicitly.
- Verify that queue identity does not alter build result, running state, stuck state or history.
- Keep this technical prerequisite limited to reads; cancellation and its confirmation follow in a separate cycle.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `jenkins-read`: retain optional queue IDs with strict unsigned integer decoding and unchanged health semantics.

## Impact

`src/jenkins.rs`, read-client tests and roadmap/review evidence. No dependencies, configuration migration, UI changes or write requests. Live Jenkins and Windows runtime verification remain outstanding.
