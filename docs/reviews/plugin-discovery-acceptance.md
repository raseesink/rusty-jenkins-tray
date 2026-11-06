# Plugin-backed discovery acceptance review

## Executed scope

Real Jenkins **2.580.2**, Temurin **25.0.5+8**, **macOS arm64**, with the exact
16-plugin mandatory closure in `tests/fixtures/jenkins-plugins.json`. All source
archives passed pinned SHA-256 checks. Startup checked active loaded versions
before publishing its owned fixture identity/readiness. Inputs were copied only
to a new temporary loopback controller home; no user controller, native vault,
public repository or SCM checkout was used.

The explicit real profile passed:

- Anonymous/API-token traversal of real Folder, OrganizationFolder and
  WorkflowMultiBranchProject objects, nested duplicate leaf names and empty
  folder/multibranch containers. Exactly ten leaves and eighteen unique resources
  were established; a seventeen-resource budget fails explicitly.
- Real branch jobs created by the plugin branch factory, preserving independent
  exact URL encodings for a slash and a literal percent sequence, plus Unicode,
  spaces and a literal plus. API name components and friendly display names are
  checked separately, with readable real snapshots and no fabricated builds.
- Cooperative discovery cancellation, including interruption after traversal has
  entered the plugin hierarchy; no partial successful result is accepted.
- Saved/reloaded distinct branch choices through ConfigStore and selected-only
  JenkinsSource/Poller reads at the original observed URLs.
- Removal of the owned controller listener and temporary home. The separate core
  profile passed again with the plugin environment input unset, retaining its
  active-build assertion-unwind child/process-group cleanup proof.

## TDD and review findings

- `/tmp/plugin-live-preflight-red.log` records missing plugin preflight/entry
  APIs before implementation. Default preflight now rejects missing inputs,
  absent archives and changed pinned bytes without starting Java.
- The first real plugin run found an over-escaped expected path: Jenkins leaves
  a literal `+` in a path segment. The fixture expectation was corrected to the
  actual API contract; production URL handling already preserved it correctly.
  No application source correction was needed.
- Review tightened staging. Copied bytes are now verified under a temporary
  `.part` filename and published only after digest verification. A default test
  proves unlisted input files are ignored, changed/missing post-preflight source
  bytes fail, partial files are removed, and an existing verified destination is
  preserved. `/tmp/plugin-live-review-red.log` records the test before its staging
  boundary existed; `/tmp/plugin-live-reviewed-default.log` records success.
- Cancellation originally occurred too early to establish interruption within
  plugin traversal. Its threshold now crosses the known hierarchy before
  cancellation. Redundant order-dependent identity assertions were removed;
  independent exact branch URLs and the selected-read set remain authoritative.
- The manual workflow has separately named core/plugin invocations and pinned
  plugin provisioning. The YAML/platform matrix parsed successfully. It has not
  run on a connected Windows runner and does not prove Windows execution.

## Evidence and limits

`/tmp/plugin-live-reviewed.log` records the actual plugin run;
`/tmp/plugin-live-core-isolation.log` records real core acceptance without plugin
inputs. Both pass. Formatting and strict all-target/all-feature Clippy pass.
The complete all-target/all-feature suite and native smoke gate pass. The strict
production report is **100% lines (8,119), functions (851), regions (12,366)**,
with no production exclusions; `/tmp/plugin-live-coverage.log` records the full
run. `/tmp/plugin-live-final-clippy.log` records strict Clippy. This is macOS-host
production coverage, not Windows execution or every test-infrastructure branch.

This fixture seeds genuine plugin model objects through public factories and
addLoadedChild; computed containers are disabled so indexing does not prune them.
It proves API traversal/identity, not SCM indexing, Jenkinsfile checkout/execution
or plugin configuration UI. Broader Jenkins/plugin versions and permissions,
Windows runtime, real login/alert presentation, notification activation and signed
public delivery remain open. Claim integration remains excluded.
