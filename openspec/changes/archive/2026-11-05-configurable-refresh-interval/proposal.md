## Why

The original Settings exposes a refresh interval, but the Rust monitor always waits 15 seconds. Users need a durable choice to balance feedback speed against controller load.

## What Changes

- Add a Settings refresh interval in whole seconds, from 1 through 1,000,000, defaulting to 15.
- Persist the interval atomically with other non-secret preferences; older documents retain the default without a read-time rewrite.
- Apply a saved change through the existing fresh monitoring revision and immediate refresh. Future automatic batches wait the configured interval after completion without overlap.
- Preserve selections, acknowledgements, activity and controller drafts; failed saves retain committed behavior and show a redacted retryable error.

## Capabilities

### New Capabilities

- `refresh-preferences`: Validated durable interval and accessible Settings editing.

### Modified Capabilities

- `selected-job-polling`: Completion-relative scheduling uses the committed interval, defaulting to 15 seconds.

## Impact

Configuration JSON gains an optional version-two field; config model, Settings, polling scheduler/worker and tests change. No dependency, credential or Jenkins API changes. Zero is rejected to avoid continuous polling; 1,000,000 seconds matches the original control's upper limit. Windows/live Jenkins verification remains separate.
