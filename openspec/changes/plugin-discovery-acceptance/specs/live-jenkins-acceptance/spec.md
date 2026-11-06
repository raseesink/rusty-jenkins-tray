## ADDED Requirements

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
