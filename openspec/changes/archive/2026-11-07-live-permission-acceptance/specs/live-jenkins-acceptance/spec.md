## ADDED Requirements

### Requirement: Real scoped permission acceptance
A separately selected owned-controller profile SHALL use pinned verified Matrix Authorization with synthetic admin, read-only and scoped-builder API tokens. It SHALL deny anonymous Overall/Read, establish the different authorized inventories through production discovery, distinguish hidden items from failed subtree requests, and verify explicit direct-read/build rejection. A denied read-only build submission SHALL create no build; one scoped-builder submission SHALL produce one subsequently observed completion. Existing core/hierarchy profiles SHALL remain independent and default tests SHALL not start a controller or download artifacts.

#### Scenario: Server filters inventory
- **WHEN** a read-only user can read two fixture jobs but cannot read other jobs or folders
- **THEN** discovery returns only the server-authorized inventory without inventing an unreadable-subtree failure or exposing hidden jobs

#### Scenario: Scoped write permissions
- **WHEN** a read-only token submits a build and a separately authorized builder token submits that job
- **THEN** the first request is explicitly rejected with no build side effect, and the second is accepted and observed as exactly one completed build

### Requirement: Permission changes retain honest monitoring state
The profile SHALL revoke and restore access to a previously observed selected job using only fixed control operations in its owned temporary fixture. Production polling SHALL keep the selected identity and prior raw snapshot/last-success evidence on access rejection, report a redacted read error and uncertain effective tray state even when acknowledged, and emit no fabricated build event. Restoration SHALL recover the same observed build without replaying a build submission or rewriting saved selection. Control acknowledgement and readiness/observation waits SHALL be bounded; unexpected control operations SHALL fail rather than changing arbitrary permissions.

#### Scenario: Selected job becomes forbidden
- **WHEN** read access is revoked after a completed build was successfully polled and acknowledged
- **THEN** the next poll retains its prior snapshot and saved choice, exposes monitoring uncertainty and emits no false completion or success notification

#### Scenario: Access restored
- **WHEN** the fixture restores that read permission
- **THEN** polling recovers at the same selected URL and build number, without a new build or saved-settings rewrite

### Requirement: Permission profile isolation and evidence
The permission profile SHALL retain verified allowlisted plugin staging, active exact-version checks, authenticated unique owned readiness, loopback-only process/home ownership and cleanup. Tokens and raw server bodies SHALL not enter retained success evidence. Documentation/manual CI SHALL name the profile explicitly and identify executed platform/versions; Windows and broader authentication/authorization schemes SHALL remain unclaimed without execution. Existing 100% production line/function/region coverage and native gates SHALL pass.

#### Scenario: Only local fixture permissions change
- **WHEN** the test requests revoke or restore
- **THEN** only the fixed synthetic job grants inside the owned controller are changed, with no user controller URL, script body or native credential input accepted
