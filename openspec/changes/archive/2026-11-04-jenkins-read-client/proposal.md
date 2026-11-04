## Why

The status and tray modules have no source of live Jenkins data. Introduce a reusable read client so discovery, polling, and the desktop can consume authenticated job data instead of synthetic statuses.

## What Changes

- Read immediate child jobs from a server/folder and typed build snapshots from a job's JSON API.
- Preserve Jenkins context paths, encoded job names, job classes, last build/success/failure metadata, queue stuck state, and color-based health/activity.
- Support anonymous access and username/API-token Basic authentication, bounded requests/responses, TLS verification, and redacted errors.
- Reject unsafe resource URLs and redirects instead of forwarding credentials outside the configured server context.

## Capabilities

### New Capabilities
- `jenkins-read`: Read child-job lists and job snapshots with validated endpoints and explicit failures.

### Modified Capabilities

None; snapshot status reuses the existing domain model.

## Impact

Adds HTTP and JSON dependencies and loopback HTTP integration tests. Recursive traversal, persistent credentials, polling, mutations, and native UI remain subsequent cycles.
