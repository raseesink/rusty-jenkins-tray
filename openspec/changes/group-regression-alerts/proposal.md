## Why

A refresh that finds many new failures currently sends one native alert for each job. Jenkins Tray grouped concurrent regressions into a summary balloon so the most important changes were easier to see.

## What Changes

- Send one summary alert for multiple eligible regressions from the same refresh.
- Show the total and up to two job/build identities. Keep each individual event in Recent activity.
- Preserve one-job alerts and existing alert filters, permission checks and sound selection.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `native-desktop-alerts` gains regression summaries.

## Impact

The shared desktop delivery path builds the summary before queuing work for either platform. Existing settings and native adapters continue to handle delivery.
