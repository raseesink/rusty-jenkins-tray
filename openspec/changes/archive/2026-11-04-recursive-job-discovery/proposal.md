## Why

The read client lists immediate children but settings must offer jobs nested inside folders and multibranch projects. The original traverses those containers; Rust needs equivalent discovery before persistent project selection can be built.

## What Changes

- Add bounded, iterative discovery returning unique leaf jobs and hierarchical name components in server depth-first order.
- Recognize folder, workflow multibranch, and organization-folder classes; preserve the original missing-color container fallback for other plugins.
- Validate every returned URL against the controller context, deduplicate normalized destinations, and stop cycles.
- Fail explicitly on unreadable subtrees or resource-limit exhaustion; never return incomplete discovery as success.
- Include optional color in immediate-child data to support compatibility classification.

## Capabilities

### New Capabilities
- `jenkins-discovery`: Recursive, bounded discovery of selectable leaf jobs.

### Modified Capabilities

None. The read boundary gains an optional metadata field without changing its existing guarantees.

## Impact

Extends the Jenkins module and HTTP integration fixtures without new dependencies. Selection persistence, polling and desktop integration remain subsequent cycles.
