## MODIFIED Requirements

### Requirement: Validate bounded import transactions
The JSON decoder SHALL reject inputs over 4 MiB, more than 128 controllers or more than 4096 total projects, malformed JSON, unknown or duplicate fields, invalid preference types/intervals, invalid endpoints, unsafe or out-of-context project URLs, empty names and duplicate normalized controller/project identities. It SHALL never return a partial candidate or silently truncate data. Loading the Rust versioned settings format through this legacy API SHALL fail.

#### Scenario: Invalid project after valid data
- **WHEN** an otherwise valid original file contains an invalid, duplicate or out-of-context project
- **THEN** no candidate is returned and existing settings are unaffected

#### Scenario: Oversized import
- **WHEN** any document/controller/project count limit is exceeded
- **THEN** decoding fails explicitly without returning a truncated candidate

## ADDED Requirements

### Requirement: Decode original indexed properties
An explicit properties decoder SHALL accept UTF-8 with optional BOM and CR/LF/CRLF line endings, blank lines and column-zero # comments. It SHALL split at the first equals sign, trim key/value and retain later equals, backslashes and inline # literally without escape/continuation processing. Missing equals and invalid UTF-8 SHALL fail. Repeated keys SHALL use their last definition with a fixed count-only override notice; unused keys SHALL produce a count-only ignored-properties notice. Key/value text SHALL NOT appear in notices, Debug or errors. Claim state SHALL be consumed and ignored as excluded.

#### Scenario: Original parser semantics
- **WHEN** a properties file contains comments, whitespace, repeated definitions and values containing equals/backslashes
- **THEN** effective original values are retained with explicit override/unused counts and no secret text in diagnostics

### Requirement: Validate properties mappings and defaults
Properties SHALL map servers.count, projects.count, servers[index].url/displayName/ignoreUntrustedCertificate/username/passwordBase64, projects[index].server/name/url, sounds.Failed/Fixed/StillFailing/Succeeded/TreatUnstableAsFailed and general.RefreshTimeInSeconds/UpdateMainWindowIcon into the shared validated candidate. Counts SHALL default zero, remain nonnegative signed-32-bit integers, and obey the same 4 MiB/128-controller/4096-project bounds. Required fields and valid server references SHALL be enforced. Only true/1/yes SHALL mean true case-insensitively; other present boolean strings SHALL mean false, while missing values SHALL use the original field defaults. Default refresh SHALL be 15 seconds, update checks enabled, display names/native alerts/sound disabled and window-icon/unstable policy enabled. Shared URL, identity, name, interval and protected credential validation SHALL apply atomically. A present username SHALL require passwordBase64; interior ASCII space/tab in Base64 SHALL be accepted like the original decoder. Invalid secrets SHALL never silently become anonymous access.

#### Scenario: Older source migration
- **WHEN** a bounded original properties file contains two servers, nested projects and Base64 credentials
- **THEN** a complete candidate preserves their normalized identities, known labels and protected credentials without persistence side effects

#### Scenario: Invalid counts or references
- **WHEN** counts overflow, exceed limits, are negative, omit required indexed fields or projects refer to an absent server
- **THEN** the entire candidate is rejected with a fixed error category

#### Scenario: Original defaults
- **WHEN** a properties source omits optional preferences, including an explicitly selected empty source
- **THEN** original properties-loader defaults are retained and unsupported enabled preferences appear as compatibility notices rather than being silently applied
