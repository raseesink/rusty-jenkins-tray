## Why

The original Run build supports a project authentication token and cause text. Rust currently supports controller credentials only, leaving token-protected remote build actions and user-supplied build causes unavailable.

## What Changes

- Add job-scoped token/cause storage in the native vault, independently of controller credentials and non-secret JSON settings.
- Add a keyboard-accessible Build options form on monitored cards with masked token entry, explicit replacement/confirmed forget, presence status and redacted errors.
- Resolve saved options on the build thread and submit encoded token/cause as POST form fields while retaining controller authentication, anonymous crumb sessions, timeout/redirect policy and one-shot submission.
- Reuse credential command ordering for background vault operations, preserve captured identity, clear sensitive drafts on close/hide/navigation and finish accepted mutations during Quit.

## Capabilities

### New Capabilities

- `project-build-options`: Validated, isolated native-vault build options and desktop editor lifecycle.

### Modified Capabilities

- `jenkins-build-trigger`: Include saved job token/cause without leaking them into URL/logging or bypassing CSRF behavior.

## Impact

Credential vault payload/identity helpers, reusable credential worker, build client/source/actions, desktop/native wiring and tests/docs/screenshots. No configuration migration; enable reqwest form encoding and its serde_urlencoded dependency. No parameter forms, job deletion, plugin tokens, credential copying across relocated identities or live Jenkins/Windows runtime claim.
