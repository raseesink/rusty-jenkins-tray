## Why

The original reads Jenkins job displayName and has a main-window display-name preference. Rust currently has only raw job paths, making customized job names unavailable and flagging this preference as unsupported during import.

## What Changes

- Read optional job displayName without changing job/build identity or health.
- Add a durable, default-off Presentation preference to show a valid friendly leaf within the existing folder path, with the raw path still visible and searchable.
- Keep raw names for absent, blank, control-bearing or oversized aliases. Search friendly names only when their presentation is enabled.
- Apply presentation-only edits locally without refreshing polling, clearing acknowledgements/activity, invalidating alert delivery or changing pending action targets.
- Preserve the legacy preference through the explicit import preference choice and remove its obsolete compatibility notice.

## Capabilities

### New Capabilities

- `project-display-names`: durable preference, friendly presentation/fallback/search and identity isolation.

### Modified Capabilities

- `jenkins-read`: request and retain optional job displayName metadata.
- `legacy-configuration-import`: preserve the now-supported legacy flag and stop warning that it is unsupported.
- `desktop-legacy-import`: include display-name preference in optional preference replacement.

## Impact

Typed snapshots/API query, version-two optional settings field, desktop presentation/settings and local-policy publication, import conversion/preview, fixture/widget tests, docs and native captures. No dependencies, secret storage changes, Claim support or settings version bump.
