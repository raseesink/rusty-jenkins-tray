## Why

The original monitor reports Jenkins culprit names for the last failed build, and its history model also supports names for the last successful build. The Rust monitor shows names for the latest build only. Once a newer build starts or succeeds, its details cannot answer who Jenkins associated with the earlier failure.

## What Changes

- Include Jenkins-reported culprit names in the last failed and last successful references read by the existing job snapshot request.
- Show the names alongside the correctly labeled history build in expanded Build details, using readable wrapping and the existing text bounds.
- Preserve the build numbers and timestamps shown at a glance in both monitor layouts.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `job-build-details`: Show correctly attributed culprit names for each available history build.

## Impact

Jenkins snapshot field selection, build detail rendering, and HTTP and desktop fixture tests on macOS and Windows.
