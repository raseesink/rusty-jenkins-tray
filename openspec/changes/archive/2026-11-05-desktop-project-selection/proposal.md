## Why

Desktop users can manage servers but must still edit JSON to select monitored jobs. The original app's server/project split needs a responsive Rust equivalent that keeps saved choices safe during discovery failures and server switching.

## What Changes

- Discover projects on a dedicated background worker using each saved controller's native vault identity, bounded HTTP and resource limits.
- Add cancellation between discovery reads, supersede stale server/reload requests and cooperatively stop/join discovery during Quit.
- Show hierarchical searchable project checkboxes, select/deselect visible results and clear all choices in Settings.
- Preserve selected jobs absent from discovery, display them as saved choices, and persist each accepted selection before updating monitoring.
- Keep discovery failure/loading/empty states explicit. Credential editing and native notifications remain later cycles.

## Capabilities

### New Capabilities
- `desktop-project-selection`: asynchronous project discovery and persisted desktop monitoring choices.

### Modified Capabilities
- `jenkins-discovery`: optional cooperative cancellation returns an explicit incomplete result between reads.

## Impact

Extends the Jenkins discovery client, adds a discovery worker/source boundary, integrates controller settings and desktop shutdown, and adds real HTTP/thread/widget tests. Reuses version-one configuration and existing credential identity without new dependencies. Maintains native-inclusive 100% production line/function/region coverage; Windows runtime proof remains separate from local macOS evidence.
