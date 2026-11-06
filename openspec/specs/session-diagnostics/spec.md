# Session diagnostics Specification

## Purpose

Identify the running application and provide safe, bounded operational context that users can explicitly copy for support.

## Requirements

### Requirement: Identify the running application
The desktop SHALL offer About from the monitor and Settings, displaying the application name, Cargo package version, license, OS and architecture. Returning SHALL restore the page from which About was opened without stopping monitoring or changing configuration. Opening About SHALL take precedence over same-frame new build requests, confirmations and settings mutations from the departing page; already accepted worker operations SHALL continue.

#### Scenario: Open from Settings
- **WHEN** the user opens About from Settings and returns
- **THEN** Settings remains the active page and monitoring continues throughout

#### Scenario: Navigate and submit in one frame
- **WHEN** About and a new build action or Settings save are activated in the same input frame
- **THEN** About opens without dispatching the new action, retaining a confirmation or changing persisted settings

### Requirement: Retain bounded session observations
The application SHALL keep at most the latest 64 ordered session events in memory. Events SHALL cover session start, accepted refresh requests, cancellation requests, accepted report totals and cancelled state, worker failure, tray failure and shutdown request. Obsolete reports SHALL NOT enter history. Repeated observations of the same terminal worker failure SHALL NOT flood history. History SHALL reset for a new session and SHALL NOT write files or send network traffic.

#### Scenario: History overflows
- **WHEN** more than 64 events are recorded
- **THEN** the oldest events are discarded and the latest 64 retain their order

#### Scenario: Superseded report
- **WHEN** a report arrives for an obsolete monitoring revision
- **THEN** it changes neither the monitoring state nor the support history

### Requirement: Copy an intentionally limited support report
About SHALL provide an explicit Copy support report action that requests clipboard transfer of plain text containing application metadata, configured server and selected-job totals and retained session observations. Diagnostic construction SHALL accept only fixed event categories, counts and booleans; labels, URLs, project/build identities, paths, credentials, request/response content and arbitrary error text SHALL NOT appear. The page SHALL explain the report's scope and memory-only lifetime, and SHALL NOT claim that a clipboard request proves delivery to the OS clipboard. Opening the page SHALL NOT copy anything.

#### Scenario: Sensitive configuration and failed read
- **WHEN** configuration and a report contain private labels, controller/job addresses and failed job reads
- **THEN** the copied support report exposes only aggregate counts and fixed categories, including the failed-job count

#### Scenario: Explicit copy
- **WHEN** the user activates Copy support report
- **THEN** exactly that generated plain-text report is requested for clipboard transfer and the page acknowledges the request
