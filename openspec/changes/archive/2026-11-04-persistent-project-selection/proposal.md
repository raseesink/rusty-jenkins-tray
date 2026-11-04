## Why

Discovery now finds nested jobs, but users cannot retain server lists or monitoring choices across restarts. Implement the configuration boundary needed by settings and the future polling worker.

## What Changes

- Support adding, editing and removing multiple normalized controller endpoints with display names.
- Persist selected leaf-job identities and hierarchical names independently per server; support individual/bulk selection and clearing a server's selection.
- Preserve relative job identities when changing a server endpoint instead of rewriting URL substrings.
- Store versioned, validated non-secret JSON through atomic file replacement; publish in-memory changes only after saving succeeds.
- Reject malformed/unsupported documents, duplicate controllers, invalid/out-of-context job URLs and invalid name paths without partial changes.

## Capabilities

### New Capabilities
- `project-configuration`: Validated multi-server settings, project selection and atomic persistence.

### Modified Capabilities

None. Reuses discovery identities and the existing URL policy.

## Impact

Adds a configuration module, atomicwrites dependency, and temporary-file integration tests. No tokens/passwords are represented in this file format. Native credential storage, legacy import, OS config-path selection and settings UI remain required later cycles.
