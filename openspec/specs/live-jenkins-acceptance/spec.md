# Live Jenkins acceptance

## Purpose

Provide reproducible real Jenkins core API evidence using only a disposable, locally owned controller and synthetic jobs.

## Requirements

### Requirement: Explicit isolated controller ownership
The live acceptance test SHALL run only when explicitly selected, require local Java and pinned WAR paths, verify the WAR SHA-256 before execution, and verify the controller version after readiness. Default tests SHALL neither download nor launch Jenkins. It SHALL own a temporary controller home and process tree, bind HTTP only to loopback under a non-root context, disable inbound agents, and verify a unique fixture identity before sending test writes. It SHALL never accept a user-supplied controller URL or use user settings/native credentials. Readiness and action waits SHALL be bounded, and owned processes/state SHALL be cleaned up on success or failure.

#### Scenario: Missing or mismatched runtime
- **WHEN** the explicit test lacks required runtime inputs or the WAR differs from the pin
- **THEN** it fails before starting a controller or sending requests

#### Scenario: Failure during acceptance
- **WHEN** a test assertion unwinds after a controller was started
- **THEN** its owned process tree is stopped/reaped and its temporary home removed

### Requirement: Exercise production core API boundaries
Against the pinned real controller, acceptance SHALL verify anonymous and API-token reads/discovery, job display names and never-built state, selected-only polling and cancellation, observed successful/failed build completion and metadata, one-shot build submission, numbered running-build abort and exact observed queue cancellation. It SHALL verify subsequent observed outcomes rather than treating POST acknowledgement as final state. Anonymous POST rejection without CSRF preparation and success through the production crumb/cookie path SHALL both be established; API-token actions SHALL work with normal CSRF protection enabled. Incompatible production behavior SHALL gain a focused failing regression before correction without weakening destination confinement, explicit errors or no-replay behavior.

#### Scenario: Anonymous build with CSRF protection
- **WHEN** an unprepared anonymous POST is rejected and the production anonymous client submits the synthetic job
- **THEN** the client succeeds using the real crumb/session path and a completed build is subsequently observed

#### Scenario: Abort and queue cancellation
- **WHEN** the production client aborts an observed running build and cancels an observed blocked queue item
- **THEN** later controller observations establish that numbered build is aborted and that exact queue item is gone

### Requirement: Reproducible bounded evidence
Documentation SHALL state runtime versions/digests, explicit invocation, synthetic-controller permissions and cleanup behavior. Success output SHALL use fixed stages/version/counts rather than credentials, controller responses or user data. Evidence SHALL distinguish real execution from fixture-only assertions and identify platform/version/plugin scenarios not exercised. Existing 100% production line/function/region coverage and native gates SHALL remain required.

#### Scenario: Platform not executed
- **WHEN** the harness runs on macOS but no Windows host is connected
- **THEN** evidence records macOS execution without claiming Windows runtime or plugin-controller parity

### Requirement: Verified optional plugin profile
A separately selected live acceptance profile SHALL require an explicit local plugin directory and a checked-in allowlist of exact versions, source URLs, SHA-256 digests and mandatory dependencies. Missing/mismatched archives SHALL fail before Java starts. Only verified allowlisted artifacts SHALL be copied into the new owned controller home, and copied bytes SHALL be verified before execution. The controller SHALL confirm each pinned plugin is active at the expected version before declaring fixture readiness. The existing core-only profile and default no-download/no-controller tests SHALL remain independent.

#### Scenario: Incomplete or modified plugin directory
- **WHEN** an explicitly selected plugin profile lacks a pinned archive or its digest differs
- **THEN** it fails preflight without launching Java or modifying a user controller

#### Scenario: Incorrect loaded plugin version
- **WHEN** a pinned plugin is inactive or loaded at another version
- **THEN** owned fixture startup fails rather than reporting successful plugin acceptance

### Requirement: Verify real hierarchy and encoded identity
Plugin-profile acceptance SHALL use genuine folder, organization-folder, workflow-multibranch and branch-job plugin objects. It SHALL verify anonymous and API-token production discovery through nested/empty containers, distinguish identical leaf names in different folders, and preserve distinct slash/literal-percent/space/Unicode branch identities and API name components. Containers SHALL not become selectable leaves. It SHALL verify exact resource budgets, cooperative cancellation, snapshots with friendly branch labels, atomic selection persistence/reload and selected-only polling at the original observed URLs. Demonstrated production incompatibilities SHALL receive failing focused HTTP regressions before correction without relaxing existing URL or no-partial-discovery contracts.

#### Scenario: Slash and literal-percent branches coexist
- **WHEN** real plugin jobs represent a branch containing a slash and a different branch containing a literal percent escape
- **THEN** discovery, saved selection, snapshot and polling retain two distinct usable URLs without decoding one into the other

#### Scenario: Empty and nested plugin containers
- **WHEN** nested folders and an organization/multibranch hierarchy coexist with empty containers and duplicated leaf names
- **THEN** production discovery returns the complete distinct leaf set and no containers, respecting resource/cancellation boundaries

### Requirement: Preserve plugin evidence boundaries
The plugin fixture SHALL remain an explicitly selected owned loopback controller with existing bounded waits, redacted stage output and process/home cleanup. Documentation and manual CI SHALL provision only the pinned allowlist. Reports SHALL identify executed versions/platforms and distinguish API traversal of factory-seeded jobs from SCM indexing, source checkout or Windows execution not performed. Production line/function/region coverage SHALL remain 100%.

#### Scenario: Seeded plugin objects without SCM indexing
- **WHEN** the fixture constructs real branch jobs through plugin factories without scanning a repository
- **THEN** evidence claims plugin API/discovery/selection compatibility, not SCM indexing or checkout correctness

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

### Requirement: Real scoped queue cancellation acceptance
The explicit restricted-controller profile SHALL submit a deliberately blocked synthetic job as administrator, capture its queue identity through a production readable snapshot and test production cancellation with a reader lacking Cancel permission and a user unable to read that job. Each denied request SHALL return the pinned controller's explicit redacted HTTP failure and retain that exact queued identity without creating a completed build. Authorized administrator cancellation SHALL be acknowledged and followed by observed absence, without inventing a build result. A subsequent request for the retired ID SHALL report an explicit HTTP failure rather than success. The test SHALL retain existing pinned plugins, role grants, bounded observations, fixed output and owned cleanup; default tests SHALL not launch a controller or download artifacts. Execution evidence SHALL distinguish macOS from unexecuted Windows behavior.

#### Scenario: Read permission does not grant cancellation
- **WHEN** a reader lacking Cancel permission requests cancellation of its observed blocked item
- **THEN** cancellation fails explicitly and an independent administrator observation retains that exact ID and no completed build

#### Scenario: Queue item is hidden from the caller
- **WHEN** a user unable to read the blocked job attempts the captured cancellation
- **THEN** the controller reports unavailable and the administrator still observes that exact queued item

#### Scenario: Authorized removal and retired identity
- **WHEN** the administrator cancels the observed item and later requests that retired ID again
- **THEN** the first acknowledgement is followed by observed absence without a completed build and the second request retains the explicit HTTP failure
