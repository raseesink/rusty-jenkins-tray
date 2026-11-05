## Why

The monitor currently shows only the last build number, despite already reading history and timing data. Users need the original app's investigation details without losing the clearer grouped layout.

## What Changes

- Show last success/failure numbers and UTC scheduling timestamps on each job card, with explicit missing-data states.
- Add keyboard-accessible expandable build details and a status tooltip covering result/running state, start time, duration/estimate, description, causes and Jenkins-reported culprits.
- Extend the existing bounded snapshot read with typed last-build causes/culprits; tolerate missing/null action metadata and unavailable negative estimates.
- Keep stale retained details clearly marked and render server text literally with bounded text/list sizes.

## Capabilities

### New Capabilities

- `job-build-details`: Readable history summaries, expandable investigation details and safe deterministic formatting.

### Modified Capabilities

- `jenkins-read`: Retain last-build cause/culprit metadata and treat unavailable estimates as absent rather than rejecting the snapshot.

## Impact

Jenkins DTO/tree query, a pure desktop detail presentation module, job-card widgets, HTTP/widget/format tests and documentation/screenshots. Add a direct dependency on the already-locked time crate for checked UTC conversion. No extra requests, credentials, settings schema or platform-specific APIs. Live Jenkins and Windows runtime remain separate verification work.
