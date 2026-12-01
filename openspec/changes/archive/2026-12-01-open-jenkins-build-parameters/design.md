## Context

The poller already reads each selected job through a bounded JSON snapshot.
Both monitor layouts and the job menu share build controls. Their browser
actions derive destinations from the configured controller and job identity.

## Goals / Non-Goals

Use one additional field projection on the existing snapshot request. Jenkins
owns the parameter widgets, browser session, validation and submission.

## Decisions

- Request `property[_class]` and `buildable`. Keep only whether the exact
  `hudson.model.ParametersDefinitionProperty` class is present and the optional
  buildability flag. Optional malformed values cannot make build history unreadable.
- Use the existing browser action path and append `build` to the validated job
  directory. Jenkins core handles a GET to that route by rendering the parameter
  form. Application credentials, job options and parameter values stay out of
  that browser command. [Jenkins 2.580.2 build routing](https://github.com/jenkinsci/jenkins/blob/jenkins-2.580.2/core/src/main/java/jenkins/model/ParameterizedJobMixIn.java)
- A retained parameterized observation suppresses ordinary submission even when
  stale. Opening the form requires a current observation, a still-selected job
  and no explicit unbuildable flag. Recheck these conditions when dispatching.

## Risks / Trade-offs

- A controller can change a job between a poll and navigation. The browser
  displays Jenkins' current response. If Jenkins reports an error, the user
  can still open the project to inspect it.
- Controllers that omit the core property marker retain the ordinary action.
  The browser can require sign-in and its own certificate trust.

## Migration Plan

Settings and vault data require no migration. Observations refresh through
existing polling.
