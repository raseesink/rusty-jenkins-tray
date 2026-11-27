## MODIFIED Requirements

### Requirement: Provide contextual default navigation
Double-clicking a job title in either monitor layout SHALL request the observed build console when raw job status is failed, unstable, or building and a last build exists. Otherwise it SHALL request the project page. Acknowledgement SHALL NOT alter this decision. A single click SHALL NOT navigate.

#### Scenario: Acknowledged failure
- **WHEN** the user double-clicks the title of an acknowledged failed job with a known last build
- **THEN** the browser request targets that build console

#### Scenario: Healthy job
- **WHEN** the user double-clicks the title of a successful idle job
- **THEN** the browser request targets its project page

#### Scenario: Compact project disclosure
- **WHEN** the user double-clicks a compact job title
- **THEN** the first click toggles disclosure and emits no browser request, and the second click opens the contextual destination without toggling disclosure again
