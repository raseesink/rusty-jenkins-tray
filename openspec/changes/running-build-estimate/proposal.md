## Why

The original Jenkins Tray shows time remaining or time over the estimate on running jobs. The Rust monitor already reads the Jenkins estimate, but currently shows only the total in expanded details.

## What Changes

- Show an estimated remaining or overrun duration next to the running build number, using the last accepted check time.
- Omit the cue when a build is complete, stale, unconfirmed, or missing usable timing.
- Keep Jenkins status and the reported total estimate available independently.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `job-build-details` gains an at-a-glance estimate for running builds.
- `jenkins-build-trigger` guards Run build during an open abort or queue confirmation.

## Impact

Monitor presentation and fixture tests. The existing polling envelope and Jenkins payload already carry the required timing.
