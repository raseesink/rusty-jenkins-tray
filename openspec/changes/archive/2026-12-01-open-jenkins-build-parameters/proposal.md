## Why

Jenkins jobs with build parameters need input before they can be run. The monitor currently offers the ordinary build submission for those jobs, so users must navigate to Jenkins independently to find the parameter form.

## What Changes

- Recognize the Jenkins build-parameter property in monitored job snapshots.
- Offer **Build with parameters…** in the monitor and its job menu for recognized parameterized jobs. Open that job's Jenkins form in the default browser.
- Keep ordinary **Run build** for jobs without a recognized parameter property. Disable the parameter form action while its observation is stale or Jenkins reports the job is unbuildable.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `jenkins-read` records parameter-property presence and optional buildability.
- `jenkins-build-trigger` provides a browser action for recognized parameterized jobs.

## Impact

Jenkins snapshot field selection and decoding, monitor build controls and job navigation, and the disposable Jenkins acceptance fixture.
