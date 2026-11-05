## Why

The desktop can monitor a prewritten configuration but has no server editor and starts empty on every ordinary launch. Users need durable, validated server settings in the application before project selection and authentication controls can be integrated.

## What Changes

- Resolve the default settings file beneath the OS configuration directory; retain an explicit --config override and credential/settings-free smoke mode.
- Add a Settings page with server list, add/edit form, selection counts, cancel, and explicit remove confirmation.
- Save through the existing atomic non-secret ConfigStore. Reject invalid/duplicate endpoints, blank display names and storage failures without publishing partial edits.
- Publish successful settings to the polling worker under a fresh revision, immediately prune removed/relocated reports and preserve unaffected acknowledgements.
- Keep secure-store entries independent: endpoint changes never copy credentials. Credential editing/cleanup and discovered project selection are subsequent cycles, not claimed here.

## Capabilities

### New Capabilities
- `desktop-controller-settings`: persistent desktop controller editor and settings-to-monitoring integration.

### Modified Capabilities
- `desktop-tray-shell`: ordinary startup uses the standard settings file instead of an ephemeral empty configuration.

## Impact

Touches desktop session/native startup, a new settings UI module, direct OS-directory dependency, tests and runtime documentation. Reuses the existing configuration schema without migration. No changes to Jenkins request/discovery semantics or secure-store identity. macOS local verification and Windows CI configuration remain distinct evidence.
