# Jenkins build trigger

## Purpose

Allow users to submit builds for selected Jenkins jobs from the monitor using existing controller authentication without blocking the desktop.

## Requirements

### Requirement: Submit a bounded authenticated build request
The client SHALL POST to the validated selected job directory's build endpoint with delay=0sec, preserving controller context and encoded job paths. It SHALL use saved username/API-token credentials or genuine anonymous access, verify TLS and refuse redirects. Credential-store failure for controller credentials or job options SHALL prevent submission. Saved job token and cause SHALL be included as application/x-www-form-urlencoded POST fields, preserving Unicode and reserved characters, and SHALL NOT enter the request URL or error messages. Absent options SHALL retain existing request behavior. A job token SHALL NOT be treated as an API-token CSRF exemption; anonymous requests SHALL still prepare a crumb/session. Each explicit activation SHALL send at most one POST with automatic transport retries disabled. HTTP 201/202 SHALL mean accepted; other statuses SHALL remain explicit failures. A POST transport failure SHALL report an uncertain outcome rather than claiming no build was queued.

#### Scenario: Submit with API token
- **WHEN** the user runs a selected job with saved controller credentials
- **THEN** exactly one build POST contains the expected Basic authentication and the application reports acceptance only for 201/202

#### Scenario: Lost response
- **WHEN** Jenkins receives the POST but closes the connection before responding
- **THEN** the application reports an unknown outcome and does not retry automatically

#### Scenario: Foreign endpoint
- **WHEN** a requested job points outside the configured origin or context or contains credentials/query/fragment
- **THEN** it is rejected before any crumb or build request

#### Scenario: Job token and cause
- **WHEN** a selected encoded job has saved token/cause options
- **THEN** exactly one POST includes those encoded form fields for that captured job and retains the existing authentication and anonymous crumb rules

#### Scenario: Options vault unavailable
- **WHEN** loading saved job options fails or their payload is corrupt
- **THEN** no crumb/build request is issued and the failure does not fall back to token-free submission

### Requirement: Support anonymous CSRF sessions
Anonymous submission SHALL first request a crumb from the controller context, retain its transient session cookie and send both cookie and crumb header on the POST. A 404 crumb endpoint SHALL permit a single crumb-free POST for controllers without a crumb issuer. Other preparation failures SHALL prevent POST. Crumb responses SHALL be bounded to 64 KiB and invalid JSON, empty/invalid crumb headers and attempts to replace authentication, routing, cookie or framing headers SHALL be rejected. API-token submission SHALL use Jenkins' documented CSRF exemption without requiring crumb access. Errors SHALL NOT include secrets, cookies, response bodies or raw URLs.

#### Scenario: Session-bound crumb
- **WHEN** the crumb endpoint returns a valid crumb and session cookie
- **THEN** both are supplied on the anonymous build POST

#### Scenario: Invalid crumb
- **WHEN** preparation returns an invalid crumb or a non-404 HTTP failure
- **THEN** no build POST occurs and a redacted preparation failure is shown

### Requirement: Provide a responsive desktop build action
Each monitored selected job without an observed Jenkins parameter property SHALL offer a keyboard-accessible Run build action when build services are available. Only one submission SHALL be in flight for the application; duplicate activations SHALL be rejected until completion. Work SHALL capture the selected controller/job identity and resolve vault credentials off the event thread. Pending and completed outcomes SHALL be associated with that identity, so settings edits cannot retarget accepted work or label another job with its result. Successful acceptance SHALL request a fresh monitoring revision without fabricating build state. Failed/uncertain results SHALL advise checking Jenkins before trying again.

#### Scenario: Submit while monitoring
- **WHEN** Run build is activated and the backend is delayed
- **THEN** the UI remains responsive, shows submission in progress and disables new submissions until the result arrives

#### Scenario: Selection changes
- **WHEN** a job is removed or its controller is relocated during submission
- **THEN** the in-flight target stays unchanged and its result is not displayed on a different job

### Requirement: Finish accepted work during shutdown
Quit SHALL reject new submissions, wait responsively for accepted work to finish and join its worker before closing. Worker panic SHALL be surfaced as an uncertain outcome with no automatic replay. Ordinary refresh/cancel, hiding and settings navigation SHALL NOT resubmit or cancel a possibly dispatched POST. Smoke mode SHALL NOT access credentials or send build requests.

#### Scenario: Quit during submission
- **WHEN** Quit is requested while a build request is running
- **THEN** the window stays responsive until completion and no second request is sent

### Requirement: Guard Run build during action confirmation
The monitor SHALL disable Run build while a build abort or queue cancellation confirmation is open. Existing confirmation controls and revalidation SHALL remain available.

#### Scenario: Confirmation overlaps a job card
- **WHEN** an abort or queue cancellation confirmation overlaps the job card
- **THEN** input to the confirmation cannot activate the underlying Run build control

### Requirement: Open the Jenkins build parameter form
The detailed and compact monitor and the keyboard-accessible job menu SHALL substitute **Build with parameters…** for **Run build** when a selected job has an observed Jenkins parameter property. The action SHALL be unavailable when the observation is stale or cancelled, the current poll worker failed, Jenkins reports the job as unbuildable, or another build action or confirmation prevents ordinary submission. Activation SHALL revalidate the selected job and open the default browser at the validated configured job directory's `build` endpoint. The desktop SHALL NOT submit a build, pass application credentials or job options to the browser, or report a build as queued from this action.

#### Scenario: Open a parameter form
- **WHEN** the user activates the action for a current buildable parameterized job under a controller context with an encoded job name
- **THEN** the browser opens that job's Jenkins form URL with the context and encoding intact and no credentials, query or fragment

#### Scenario: Retained parameter observation
- **WHEN** a selected job's retained parameter observation is stale or Jenkins reports it as unbuildable
- **THEN** its parameter form control is unavailable and it does not offer direct submission
