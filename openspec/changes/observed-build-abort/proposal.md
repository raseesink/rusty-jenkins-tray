## Why

The original monitor can abort a running build, but Rust has no equivalent. Add explicit abort of an observed numbered build without the original lastBuild retargeting race.

## What Changes

- Add a card Abort build action and keyboard-accessible confirmation naming the exact job/controller and positive build number.
- Require a selected job with a latest accepted, non-cancelled/non-error snapshot explicitly reporting that numbered build as running; revalidate before confirmation and never silently retarget.
- POST once to the numbered build's stop endpoint using controller authentication or anonymous crumb/session handling. Do not send job build tokens/cause or escalate to term/kill.
- Share the existing background action slot with Run build; preserve captured operation identity through refresh, settings changes and responsive Quit.
- Report accepted abort requests separately from queued builds, refresh after acceptance and keep observed state unchanged until polling confirms it.

## Capabilities

### New Capabilities

- `jenkins-build-abort`: Numbered abort HTTP behavior, observed-target confirmation and shared action lifecycle.

### Modified Capabilities

None. Existing build submission/CSRF, saved options and monitoring contracts remain unchanged.

## Impact

Jenkins action client, build source/worker, monitor confirmation and operation-specific feedback, tests/docs and a native fixture screenshot. No dependency, settings schema or vault mutation. Queue cancellation, forced termination, live Jenkins and Windows runtime verification remain separate work.
