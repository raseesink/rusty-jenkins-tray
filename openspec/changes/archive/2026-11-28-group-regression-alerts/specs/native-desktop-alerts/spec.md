## ADDED Requirements

### Requirement: Group simultaneous regressions into one native alert

When desktop alerts are enabled, two or more eligible regressions in the same accepted refresh SHALL produce one summary request. The summary SHALL report the total and include the first two controller, job and build identities in accepted event order, with an additional count when more are present. Payload text SHALL remain bounded and use the existing sanitization and platform escaping. A single regression SHALL retain its individual alert. Other event kinds SHALL retain individual alerts in their original order. Each eligible event SHALL remain individually recorded under existing Recent activity limits. Existing permission, filtering and custom sound rules SHALL apply.

#### Scenario: A refresh observes several regressions

- **WHEN** a refresh emits several eligible regressions and a recovery
- **THEN** one regression summary and one recovery alert are requested and all events remain individually visible in Recent activity

#### Scenario: Filtered and repeated regressions

- **WHEN** an acknowledged, muted, stale or repeated observation produces no eligible regression event
- **THEN** it contributes neither to the summary count nor to preview identities
