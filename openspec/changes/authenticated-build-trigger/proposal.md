## Why

The monitor can now open Jenkins, but users still cannot run a job from the application as they could in the original Jenkins Tray. Add the end-to-end build action using saved controller API-token credentials and safe anonymous CSRF handling.

## What Changes

- Add a keyboard-accessible Run build action for selected monitored jobs, with asynchronous submission and per-job outcome feedback.
- Reuse current vault credentials without falling back to anonymous on vault failures. API tokens use Jenkins' CSRF exemption; anonymous requests obtain a crumb and session cookie when enabled.
- Submit one build POST per explicit activation without automatic retries or redirects; distinguish unknown transport outcomes from confirmed acceptance.
- Disable duplicate submission while work is in flight; refresh monitoring after acceptance and wait responsively for accepted work on exit.

## Capabilities

### New Capabilities

- `jenkins-build-trigger`: Bounded, authenticated build requests and responsive desktop submission lifecycle.

### Modified Capabilities

None.

## Impact

Jenkins client, desktop session/native service wiring, background build-action model, HTTP and widget/lifecycle tests. Enable reqwest cookie support for transient crumb sessions. No settings schema change. Per-project build tokens/cause, parameter-entry forms and queue tracking remain separate follow-up capabilities; this action uses the standard job build endpoint.
