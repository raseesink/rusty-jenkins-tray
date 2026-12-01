## ADDED Requirements

### Requirement: Open the Jenkins build parameter form
The detailed and compact monitor and the keyboard-accessible job menu SHALL substitute **Build with parameters…** for **Run build** when a selected job has an observed Jenkins parameter property. The action SHALL be unavailable when the observation is stale or cancelled, the current poll worker failed, Jenkins reports the job as unbuildable, or another build action or confirmation prevents ordinary submission. Activation SHALL revalidate the selected job and open the default browser at the validated configured job directory's `build` endpoint. The desktop SHALL NOT submit a build, pass application credentials or job options to the browser, or report a build as queued from this action.

#### Scenario: Open a parameter form
- **WHEN** the user activates the action for a current buildable parameterized job under a controller context with an encoded job name
- **THEN** the browser opens that job's Jenkins form URL with the context and encoding intact and no credentials, query or fragment

#### Scenario: Retained parameter observation
- **WHEN** a selected job's retained parameter observation is stale or Jenkins reports it as unbuildable
- **THEN** its parameter form control is unavailable and it does not offer direct submission

## MODIFIED Requirements

### Requirement: Provide a responsive desktop build action
Each monitored selected job without an observed Jenkins parameter property SHALL offer a keyboard-accessible Run build action when build services are available. Only one submission SHALL be in flight for the application; duplicate activations SHALL be rejected until completion. Work SHALL capture the selected controller/job identity and resolve vault credentials off the event thread. Pending and completed outcomes SHALL be associated with that identity, so settings edits cannot retarget accepted work or label another job with its result. Successful acceptance SHALL request a fresh monitoring revision without fabricating build state. Failed/uncertain results SHALL advise checking Jenkins before trying again.

#### Scenario: Submit while monitoring
- **WHEN** Run build is activated and the backend is delayed
- **THEN** the UI remains responsive, shows submission in progress and disables new submissions until the result arrives

#### Scenario: Selection changes
- **WHEN** a job is removed or its controller is relocated during submission
- **THEN** the in-flight target stays unchanged and its result is not displayed on a different job
