## Why

The pinned real Jenkins permissions test on Windows returned `TriggerError::Uncertain` for a retired queue item where the macOS fixture observed HTTP 500. The Windows result leaves the scoped cancellation and replacement-item checks incomplete.

## What Changes

- Identify why the disposable Windows controller did not deliver the expected HTTP response within the existing fixture bounds.
- Correct the failing boundary and run the real Windows permissions profile through retired and replacement queue identities.
- Preserve the one-shot cancellation contract, explicit HTTP failures, transport uncertainty, and owned-loopback cleanup.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. The existing `live-jenkins-acceptance` spec already requires an explicit HTTP failure for the retired queue ID.

## Impact

Windows live Jenkins acceptance and its recorded evidence. The checked-in Jenkins runtime and plugin pins remain the fixture inputs.
