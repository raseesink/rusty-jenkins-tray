# Jenkins build parameter form review

The initial loopback test failed because the snapshot request omitted parameter
metadata. The monitor test failed because the form action was missing. The
implementation projects the exact Jenkins core property and optional
buildability in the existing snapshot request. It opens the validated job's
`build` route from both layouts and the keyboard menu. Widget tests verify the
encoded context path, browser command, zero desktop submissions, and unavailable
states.

Review reproduced a valid JSON response where an out-of-range number in optional
metadata hid the whole job. The decoder now examines the raw field, recognizes
object properties with the exact core class, and reads only boolean
buildability. The regression verifies retained build history and the recognized
property even when adjacent data is incompatible. Truncated JSON still produces
a redacted payload error. A dispatch test verifies that an unavailable job
cannot open a browser after a form command has been captured.

The disposable Jenkins 2.580.2 fixture recognizes a job with a space in its
name and serves a real parameter input at the app's encoded form URL. Jenkins
deliberately returns HTTP 405 with the HTML form. The fixture reserves an
absent agent label so a scheduling attempt would remain visible in the queue.
The GET resulted in zero builds and zero queued tasks for that job. The three profiles
verify their owned controller cleanup. [Jenkins form template](https://github.com/jenkinsci/jenkins/blob/jenkins-2.580.2/core/src/main/resources/hudson/model/ParametersDefinitionProperty/index.jelly)

Apple Silicon and Intel macOS under Rosetta each passed 718 instrumented test
executions including native smoke, with 100% of 11,823 lines, 1,259 functions
and 18,018 regions. Formatting and strict macOS Clippy passed.

The browser handles sign-in and parameter entry. Windows verification covers
source and Clippy. Interactive Windows acceptance remains open.
